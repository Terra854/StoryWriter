//! Daily backups are private to one device, project identity and physical source folder.
//! Each run reuses the manual backup's inventory, verification and exclusive publication.
use super::{create_bound_backup, destination, identity, regular_metadata, SEAL};
use crate::services::project_store::json_store::{read_json, write_json};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};
use time::OffsetDateTime;
use uuid::Uuid;

const ACCESS: &str = "Cannot access automatic backup settings. Check local permissions.";
const INVALID: &str =
    "Cannot read the daily backup schedule. Turn off daily backups and set them up again.";

/// Reject unrecognized actions and options before starting any copy.
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Action {
    Check,
    Enable { parent: PathBuf },
    Disable,
}

/// The active project's identity must agree with the source before any automatic copy.
#[derive(Deserialize)]
pub struct Request {
    source: PathBuf,
    project_id: String,
    #[serde(flatten)]
    action: Action,
}

/// Only a recognized device-local schedule may trigger automatic copies.
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Schedule {
    parent: PathBuf,
    last_success: i64,
    last_folder: String,
}

/// A disconnected destination remains configured and can be disabled or retried.
#[derive(Serialize, Debug)]
pub struct Status {
    schedule: Option<Schedule>,
    error: Option<String>,
}

/// Serialize checks across windows, including disable and reconfigure while a copy is running.
pub fn update(storage: &Path, request: Request) -> Result<Status, String> {
    update_at(storage, request, OffsetDateTime::now_utc())
}

/// Resolve the approved destination on every run. A newly mounted drive cannot silently
/// inherit permission from the previous drive even if it appears at the very same path.
fn validate_target(
    root: &Path,
    project_id: &str,
    parent: &Path,
    previous: Option<&Schedule>,
) -> Result<(), String> {
    if !parent.is_absolute()
        || !regular_metadata(parent)?.is_dir()
        || parent.canonicalize().ok().as_deref() != Some(parent)
    {
        return Err("Reconnect the original backup destination or choose a new folder.".into());
    }
    if identity(root)? != project_id {
        return Err("The project identity changed. Reopen the project.".into());
    }
    if let Some(saved) = previous {
        let prior = destination(parent, &saved.last_folder)?;
        if !regular_metadata(&prior).is_ok_and(|meta| meta.is_dir())
            || !regular_metadata(&prior.join(SEAL)).is_ok_and(|meta| meta.is_file())
        {
            return Err("The last daily backup is missing. Reconnect the original drive or select the destination again.".into());
        }
    }
    Ok(())
}

/// Use a supplied time so tests can exercise elapsed days without changing the clock.
fn update_at(storage: &Path, request: Request, now: OffsetDateTime) -> Result<Status, String> {
    let Request { source, project_id, action } = request;
    if !source.is_absolute() || !regular_metadata(&source)?.is_dir() {
        return Err("Open a local project to manage automatic backups.".into());
    }
    let root = source.canonicalize().map_err(|_| "The project folder is unavailable.")?;
    let id = Uuid::parse_str(&project_id).map_err(|_| "Invalid project identity.")?;
    let key = Sha256::digest(root.as_os_str().as_encoded_bytes());
    let folder = storage.join("backup-schedules");
    let path = folder.join(format!("{id}-{key:x}.json"));
    let off = Status { schedule: None, error: None };
    let checking = matches!(action, Action::Check);
    if checking && !path.try_exists().map_err(|_| ACCESS)? {
        return Ok(off);
    }
    fs::create_dir_all(&folder).map_err(|_| ACCESS)?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path.with_extension("lock"))
        .map_err(|_| ACCESS)?;
    lock.lock().map_err(|_| ACCESS)?;

    // Disabling must still work if the saved settings are unrecognized or damaged.
    if matches!(action, Action::Disable) {
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(ACCESS.into()),
        }
        return Ok(off);
    }
    let previous: Option<Schedule> = if path.try_exists().map_err(|_| ACCESS)? {
        Some(read_json(&path).map_err(|_| INVALID)?)
    } else {
        None
    };
    let timestamp = now.unix_timestamp();
    if checking {
        let Some(saved) = &previous else { return Ok(off) };
        if (0..86_400).contains(&timestamp.saturating_sub(saved.last_success)) {
            return Ok(Status { schedule: previous, error: None });
        }
    }

    let name = format!(
        "StoryWriter {:04}-{:02}-{:02} {:02}-{:02}-{:02} UTC {}",
        now.year(),
        u8::from(now.month()),
        now.day(),
        now.hour(),
        now.minute(),
        now.second(),
        &Uuid::new_v4().simple().to_string()[..8]
    );
    let result = (|| {
        let parent = match action {
            Action::Check => previous.as_ref().ok_or(INVALID)?.parent.clone(),
            Action::Enable { parent } => parent,
            Action::Disable => unreachable!(),
        };
        if !parent.is_absolute() || !regular_metadata(&parent)?.is_dir() {
            return Err("Choose a regular local destination folder.".into());
        }
        let parent = if checking {
            parent
        } else {
            parent.canonicalize().map_err(|_| "Cannot locate the backup folder.")?
        };
        validate_target(&root, &project_id, &parent, previous.as_ref().filter(|_| checking))?;
        let target = parent.join(&name);
        create_bound_backup(&root, &target, Some(&project_id))?;
        let saved = Schedule { parent, last_success: timestamp, last_folder: name };
        write_json(&path, &saved).map_err(|_| {
            "The copy was verified, but the schedule could not be saved. Check local permissions."
        })?;
        Ok::<Schedule, String>(saved)
    })();
    match result {
        Ok(saved) => Ok(Status { schedule: Some(saved), error: None }),
        Err(reason) if checking => Ok(Status { schedule: previous, error: Some(reason) }),
        Err(reason) => Err(reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::project_store::{
        backup::restore_backup, project_lifecycle::create_project,
    };

    /// Reopening or checking twice cannot duplicate a copy. Failure leaves the due date intact.
    #[test]
    fn verified_daily_copy_retries_and_preserves_previous_versions() {
        let temp = tempfile::tempdir().unwrap();
        let project = create_project(temp.path(), "Harbor").unwrap();
        let root = PathBuf::from(&project.path);
        let storage = temp.path().join("settings");
        let parent = temp.path().join("copies");
        fs::create_dir(&parent).unwrap();
        let run = |action, seconds| {
            update_at(
                &storage,
                Request { source: root.clone(), project_id: project.id.to_string(), action },
                OffsetDateTime::UNIX_EPOCH + time::Duration::seconds(seconds),
            )
        };
        assert!(run(Action::Check, 0).unwrap().schedule.is_none());
        assert!(!storage.exists());
        assert!(run(Action::Enable { parent: root.clone() }, 0).is_err());
        let first = run(Action::Enable { parent: parent.clone() }, 0).unwrap().schedule.unwrap();
        assert_eq!(
            run(Action::Check, 86_399).unwrap().schedule.unwrap().last_folder,
            first.last_folder
        );
        let offline = temp.path().join("unplugged");
        fs::rename(&parent, &offline).unwrap();
        let failed = run(Action::Check, 86_400).unwrap();
        assert!(failed.error.is_some());
        assert_eq!(failed.schedule.unwrap().last_success, 0);
        // A different device now occupies the same path. It must receive no author data.
        fs::create_dir(&parent).unwrap();
        assert!(run(Action::Check, 86_401).unwrap().error.is_some());
        assert_eq!(fs::read_dir(&parent).unwrap().count(), 0);
        fs::remove_dir(&parent).unwrap();
        fs::rename(&offline, &parent).unwrap();
        let second = run(Action::Check, 86_401).unwrap().schedule.unwrap();
        assert_ne!(first.last_folder, second.last_folder);
        let restored = temp.path().join("restored");
        restore_backup(&parent.join(first.last_folder), &restored).unwrap();
        // A restore keeps the original UUID but does not inherit permission to copy files.
        assert!(update_at(
            &storage,
            Request { source: restored, project_id: project.id.to_string(), action: Action::Check },
            OffsetDateTime::now_utc()
        )
        .unwrap()
        .schedule
        .is_none());
        assert!(run(Action::Disable, 86_402).unwrap().schedule.is_none());
        assert!(run(Action::Check, 200_000).unwrap().schedule.is_none());
        assert_eq!(fs::read_dir(&parent).unwrap().count(), 2);
    }

    /// Unknown settings must never authorize a fallback copy. Disable remains a safe reset.
    #[test]
    fn unsupported_schedules_require_an_explicit_reset() {
        let temp = tempfile::tempdir().unwrap();
        let project = create_project(temp.path(), "Hills").unwrap();
        let parent = temp.path().join("copies");
        let storage = temp.path().join("settings");
        fs::create_dir(&parent).unwrap();
        let run = |action, day| {
            update_at(
                &storage,
                Request {
                    source: PathBuf::from(&project.path),
                    project_id: project.id.to_string(),
                    action,
                },
                OffsetDateTime::UNIX_EPOCH + time::Duration::days(day),
            )
        };
        run(Action::Enable { parent: parent.clone() }, 0).unwrap();
        let path = fs::read_dir(storage.join("backup-schedules"))
            .unwrap()
            .map(|item| item.unwrap().path())
            .find(|path| path.extension().is_some_and(|ext| ext == "json"))
            .unwrap();
        let mut saved: serde_json::Value = read_json(&path).unwrap();
        saved["unsupported_option"] = true.into();
        write_json(&path, &saved).unwrap();
        assert!(run(Action::Check, 2).is_err());
        assert!(run(Action::Enable { parent: parent.clone() }, 2).is_err());
        assert_eq!(fs::read_dir(&parent).unwrap().count(), 1);
        assert!(run(Action::Disable, 2).unwrap().schedule.is_none());
        assert!(run(Action::Check, 3).unwrap().schedule.is_none());
    }

    /// An old window must not back up a different project placed at the original path.
    #[test]
    fn stale_workspace_cannot_authorize_a_copy() {
        let temp = tempfile::tempdir().unwrap();
        let project = create_project(temp.path(), "Forest").unwrap();
        let parent = temp.path().join("copies");
        fs::create_dir(&parent).unwrap();
        let request = serde_json::from_value(serde_json::json!({
            "source": project.path, "project_id": Uuid::new_v4().to_string(),
            "action": "enable", "parent": parent
        }))
        .unwrap();
        assert!(update(&temp.path().join("settings"), request).is_err());
        assert_eq!(fs::read_dir(parent).unwrap().count(), 0);
    }
}
