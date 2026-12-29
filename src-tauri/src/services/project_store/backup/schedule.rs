//! Daily backups are private to one device, project identity and physical source folder.
//! Each run reuses the manual backup's inventory, verification and exclusive publication.
mod receipts;
mod retention;
#[cfg(test)]
mod retention_tests;
use super::{create_bound_backup, destination, identity, regular_metadata, storage, verify};
use crate::services::project_store::json_store::{read_json, write_json};
use receipts::Catalog;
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

/// Only the native receipt catalog can select exact folders. The author chooses how many to keep.
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Action {
    Check,
    Enable { parent: PathBuf },
    Disable,
    PreviewCleanup { minimum: Option<usize> },
    ApplyCleanup { minimum: usize, token: String },
}

/// Bind every action to the workspace path and identity.
#[derive(Deserialize)]
pub struct Request {
    source: PathBuf,
    project_id: String,
    #[serde(flatten)]
    action: Action,
}

/// Older schedules have no catalog. Their previous copies never become retirement candidates.
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Schedule {
    parent: PathBuf,
    last_success: i64,
    last_folder: String,
    #[serde(default)]
    schedule_id: Option<Uuid>,
    #[serde(default)]
    last_bytes: Option<u64>,
}

/// No saved setting represents consent to retire any future copies.
#[derive(Serialize, Debug)]
pub struct Status {
    schedule: Option<Schedule>,
    error: Option<String>,
    available_bytes: Option<u64>,
    review: Option<retention::Review>,
    retired_folder: Option<String>,
}

/// Display the last acknowledged success independently of a later disconnected drive.
fn status(schedule: Option<Schedule>, error: Option<String>) -> Status {
    let available_bytes = schedule.as_ref().and_then(|s| storage::available(&s.parent));
    Status { schedule, error, available_bytes, review: None, retired_folder: None }
}

/// Protect create, restore and retirement across windows and desktop processes without
/// creating locks inside a project, the selected destination or a verified backup.
pub(crate) fn operation_lock(storage: &Path) -> Result<fs::File, String> {
    fs::create_dir_all(storage).map_err(|_| ACCESS)?;
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(storage.join("backup-operations.lock"))
        .map_err(|_| ACCESS)?;
    file.try_lock()
        .map_err(|_| "Another backup or restore is running. Retry after it finishes.")?;
    Ok(file)
}

/// Only the active project checks for due copies. Device-local state stays outside the backup.
pub fn update(storage: &Path, request: Request) -> Result<Status, String> {
    update_at(storage, request, OffsetDateTime::now_utc())
}

/// An old schedule may renew automatically only after checking a complete, healthy copy.
/// Receipt-backed schedules additionally require the original source and destination objects.
fn confirmed(
    path: &Path,
    saved: &Schedule,
    root: &Path,
    project: &str,
) -> Result<Option<Catalog>, String> {
    storage::directory_id(&saved.parent)?;
    if let Some(catalog) = Catalog::load(path, saved, root, project)? {
        catalog.validate(catalog.copies.last().ok_or(INVALID)?)?;
        Ok(Some(catalog))
    } else {
        let prior = destination(&saved.parent, &saved.last_folder)?;
        storage::directory_id(&prior)?;
        if verify(&prior)?.project_id != project {
            return Err(INVALID.into());
        }
        Ok(None)
    }
}

/// A supplied clock makes rollback and restart scenarios deterministic in native tests.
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
    let pending = path.with_extension("pending");
    let checking = matches!(action, Action::Check);
    if checking
        && !path.try_exists().map_err(|_| ACCESS)?
        && !pending.try_exists().map_err(|_| ACCESS)?
    {
        return Ok(status(None, None));
    }
    let _lock = operation_lock(storage)?;
    fs::create_dir_all(&folder).map_err(|_| ACCESS)?;
    if identity(&root)? != project_id {
        return Err("The project identity changed. Reopen the project.".into());
    }
    if matches!(action, Action::Disable) {
        // A disabled grant cannot be resurrected by an interrupted publication.
        if pending.try_exists().map_err(|_| ACCESS)? {
            super::publish_exclusive(
                &pending,
                &path.with_extension(format!("{}.inactive", Uuid::new_v4())),
            )?;
        }
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(ACCESS.into()),
        }
        return Ok(status(None, None));
    }
    if let Some(recovered) = receipts::reconcile(&path, &root, &project_id)? {
        // Never replay an explicit request over a just-reconciled copy.
        return Ok(status(Some(recovered), None));
    }
    let previous: Option<Schedule> = if path.try_exists().map_err(|_| ACCESS)? {
        Some(read_json(&path).map_err(|_| INVALID)?)
    } else {
        None
    };
    let timestamp = now.unix_timestamp();
    if checking {
        let Some(saved) = &previous else { return Ok(status(None, None)) };
        if timestamp < saved.last_success {
            return Ok(status(
                previous,
                Some("The clock moved backwards. Check the date and retry later.".into()),
            ));
        }
        if timestamp.saturating_sub(saved.last_success) < 86_400 {
            return Ok(status(previous, None));
        }
    }
    if matches!(action, Action::PreviewCleanup { .. } | Action::ApplyCleanup { .. }) {
        let saved = previous.as_ref().ok_or("Enable daily backups first.")?;
        let mut catalog = confirmed(&path, saved, &root, &project_id)?.ok_or(
            "Older backups are protected. A new verified daily copy is needed for storage review.",
        )?;
        let mut response = status(previous, None);
        match action {
            Action::PreviewCleanup { minimum } => {
                response.review = Some(retention::review(&catalog, minimum)?)
            }
            Action::ApplyCleanup { minimum, token } => {
                response.retired_folder =
                    Some(retention::apply(&path, &mut catalog, minimum, &token)?);
            }
            _ => unreachable!(),
        }
        return Ok(response);
    }
    let result = (|| {
        let mut catalog = match action {
            Action::Check => {
                let saved = previous.as_ref().ok_or(INVALID)?;
                match confirmed(&path, saved, &root, &project_id)? {
                    Some(catalog) => catalog,
                    None => Catalog::new(&root, &project_id, &saved.parent)?,
                }
            }
            Action::Enable { parent } => {
                if !parent.is_absolute() || !regular_metadata(&parent)?.is_dir() {
                    return Err("Choose a regular local destination folder.".into());
                }
                Catalog::new(
                    &root,
                    &project_id,
                    &parent.canonicalize().map_err(|_| "Cannot locate the backup folder.")?,
                )?
            }
            _ => unreachable!(),
        };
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
        let target = catalog.parent.join(&name);
        create_bound_backup(&source, &target, Some((&project_id, &root)), |stage, index| {
            catalog.prepare(&path, stage, index, name, timestamp)
        })?;
        catalog.commit(&path).map_err(|_| "The copy was verified, but its receipt is pending. Retry to reconcile it before making another copy.".to_string())
    })();
    match result {
        Ok(saved) => Ok(status(Some(saved), None)),
        Err(reason) if checking => Ok(status(previous, Some(reason))),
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
