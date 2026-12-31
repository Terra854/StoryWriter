//! Allowlisted recovery telemetry and consent-scoped diagnostic captures.
use crate::models::ai_harness_structured_responses::ResponseRecoveryTrace;
use crate::services::project_store::{
    jsonl_store::append_jsonl, manifest_repository::read_manifest,
    recent_projects::default_app_data_dir,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
};

/// Only the local consent panel receives the destination path.
#[derive(Debug, Serialize)]
pub struct CaptureStatus {
    pub enabled: bool,
    pub location: String,
    pub expires_at: Option<u64>,
}

/// In-memory consent cannot be revived by editing a project or restarting the app.
static APPROVALS: LazyLock<Mutex<HashMap<PathBuf, u64>>> = LazyLock::new(Default::default);
const CLEANUP: &str = "Diagnostic cleanup incomplete. Check write permissions and retry purge.";
const FAILED: &str =
    "Diagnostic capture could not be written. Check permissions or disable capture.";

/// Ensure a project cannot redirect diagnostics into another directory through a symlink.
fn check_path(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_symlink() => Err("Refusing a linked diagnostic path.".into()),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(_) => Err(CLEANUP.into()),
    }
}

/// Remove only exact generated filenames. Directories and links are not deletion targets.
fn remove_file(path: &Path) -> Result<(), String> {
    check_path(path)?;
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(_) => Err(CLEANUP.into()),
    }
}

/// The previous trace schema included raw provider text and has no unexpired consent.
pub fn purge_legacy(root: &Path) -> Result<(), String> {
    let dir = root.join("ai/traces");
    check_path(&root.join("ai"))?;
    check_path(&dir)?;
    for name in [
        "response-recovery.jsonl",
        "rewrite-response-recovery.jsonl",
        "expand-response-recovery.jsonl",
        "condense-response-recovery.jsonl",
    ] {
        remove_file(&dir.join(name))?;
    }
    Ok(())
}

/// Project-specific raw capture files live outside the project and its export surface.
pub struct CaptureStore {
    root: PathBuf,
    path: PathBuf,
}

impl CaptureStore {
    /// Explicit app data and project roots keep filesystem tests independent from real profiles.
    pub fn new(root: &Path, app: &Path) -> Result<Self, String> {
        let root = root.canonicalize().map_err(|_| "Project is unavailable.")?;
        let hash = Sha256::digest(root.as_os_str().as_encoded_bytes());
        let path = app.join("ai/captures").join(format!("{hash:x}.jsonl"));
        Ok(Self { root, path })
    }

    /// Recheck all locations immediately before reading consent or writing records.
    fn prepare(&self) -> Result<(), String> {
        purge_legacy(&self.root)?;
        if let Some(parent) = self.path.parent() {
            if let Some(ai) = parent.parent() {
                check_path(ai)?;
            }
            check_path(parent)?;
        }
        check_path(&self.path)
    }

    /// Expired consent is revoked before attempting cleanup, including on deletion failure.
    fn expire(&self, approvals: &mut HashMap<PathBuf, u64>, now: u64) -> Result<(), String> {
        if !approvals.get(&self.path).is_some_and(|expiry| *expiry > now) {
            approvals.remove(&self.path);
            remove_file(&self.path)?;
        }
        Ok(())
    }

    /// Enable a bounded capture, expire it on access, or remove the current project’s traces.
    pub fn manage(
        &self,
        action: &str,
        ttl: Option<u64>,
        now: u64,
    ) -> Result<CaptureStatus, String> {
        let mut approvals = APPROVALS.lock().map_err(|_| CLEANUP)?;
        if action == "purge" {
            approvals.remove(&self.path);
        }
        self.prepare()?;
        self.expire(&mut approvals, now)?;
        match action {
            "enable" => {
                let ttl = ttl
                    .filter(|s| (1..=3600).contains(s))
                    .ok_or("Choose a capture lifetime between 1 and 3600 seconds.")?;
                remove_file(&self.path)?;
                approvals.insert(
                    self.path.clone(),
                    now.checked_add(ttl).ok_or("Invalid capture lifetime.")?,
                );
            }
            "purge" => remove_file(&self.root.join("ai/traces/recovery-v2.jsonl"))?,
            "status" => {}
            _ => return Err("Unknown capture action.".into()),
        }
        let expires_at = approvals.get(&self.path).copied();
        Ok(CaptureStatus {
            enabled: expires_at.is_some(),
            location: self.path.to_string_lossy().into_owned(),
            expires_at,
        })
    }

    /// Always retain a small structural record. Raw capture is limited to known control fields,
    /// since free-form prose and arbitrary provider metadata have no reliable provenance.
    pub fn record(&self, event: &ResponseRecoveryTrace, raw: &str, now: u64) -> Result<(), String> {
        let mut approvals = APPROVALS.lock().map_err(|_| CLEANUP)?;
        self.prepare()?;
        self.expire(&mut approvals, now)?;
        let path = self.root.join("ai/traces/recovery-v2.jsonl");
        check_path(&path)?;
        append_jsonl(path, event).map_err(|_| FAILED)?;
        if approvals.contains_key(&self.path) {
            if !safe_control(raw, &event.workflow) {
                return Err(
                    "Skipped an unsafe raw capture. Only control envelopes can be captured.".into(),
                );
            }
            append_jsonl(&self.path, &raw).map_err(|_| FAILED)?;
        }
        Ok(())
    }
}

/// A duplicate-field payload or arbitrary string could smuggle content past post-parse inspection.
fn safe_control(raw: &str, workflow: &str) -> bool {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Envelope {
        workflow: String,
        status: String,
    }
    raw.len() <= 256
        && serde_json::from_str::<Envelope>(raw).is_ok_and(|v| {
            matches!(
                workflow,
                "assistant_chat" | "continuity_audit" | "rewrite" | "expand" | "condense"
            ) && v.workflow == workflow
                && matches!(v.status.as_str(), "success" | "error" | "failed" | "refused")
        })
}

/// Use Unix seconds so the panel can display the same absolute expiration.
fn now() -> u64 {
    time::OffsetDateTime::now_utc().unix_timestamp().max(0) as u64
}

/// Expose capture controls only for an actual StoryWriter project.
pub fn manage_capture(
    root: &Path,
    action: &str,
    ttl: Option<u64>,
) -> Result<CaptureStatus, String> {
    read_manifest(root).map_err(|_| "Open a StoryWriter project to manage captures.")?;
    CaptureStore::new(root, &default_app_data_dir()?)?.manage(action, ttl, now())
}

/// Use the same consent rules for assistant, selection and continuity recovery.
pub fn write_trace(root: &Path, event: &ResponseRecoveryTrace, raw: &str) -> Result<(), String> {
    CaptureStore::new(root, &default_app_data_dir()?)?.record(event, raw, now())
}

/// Raw records are session-scoped. Remove only application-owned capture filenames at startup.
pub fn expire_startup_captures() -> Result<(), String> {
    let app = default_app_data_dir()?;
    let dir = app.join("ai/captures");
    check_path(&app.join("ai"))?;
    check_path(&dir)?;
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
        Err(_) => return Err(CLEANUP.into()),
    };
    for entry in entries {
        let path = entry.map_err(|_| CLEANUP)?.path();
        if path.extension().is_some_and(|v| v == "jsonl")
            && path
                .file_stem()
                .and_then(|v| v.to_str())
                .is_some_and(|name| name.len() == 64 && name.bytes().all(|c| c.is_ascii_hexdigit()))
        {
            remove_file(&path)?;
        }
    }
    Ok(())
}
