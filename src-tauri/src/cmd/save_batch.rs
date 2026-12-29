//! Keep resumable Save All receipts separate from canonical projects and protected draft text.
use crate::services::project_store::{
    atomic_write::{disk_version, verify_project},
    json_store::{read_json, write_json},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::Manager;
use uuid::Uuid;

/// Serialize the read/check/replace step across windows. No project content is written here.
static RECEIPTS: Mutex<()> = Mutex::new(());

/// The ordered list and its generation identities are frozen at admission.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Target {
    id: String,
    title: String,
    story_id: Option<String>,
    document_id: Option<String>,
    entry_id: Option<String>,
    generation: u64,
    session: String,
    expected_version: Option<String>,
    status: Status,
    committed_version: Option<String>,
    warning: bool,
}

/// Pending includes a process exit between publication and acknowledgement. Never replay it blindly.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Status {
    Pending,
    Saved,
    Conflicted,
    Failed,
    Skipped,
}

/// Keep versioned acknowledgements, never free-form errors, prompts or manuscript bodies.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Receipt {
    operation: Uuid,
    revision: u64,
    started: u64,
    targets: Vec<Target>,
}

/// Every mutation names a single operation. Dismiss is conditional on the exact version reviewed.
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
enum Action {
    List,
    Begin { batch: Receipt },
    Update { batch: Receipt },
    Dismiss { operation: Uuid, revision: u64 },
}

/// The project ID alone is insufficient when working with two copies of the same project.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    project_path: PathBuf,
    project_id: String,
    resolved_root: PathBuf,
    #[serde(flatten)]
    action: Action,
}

impl Receipt {
    /// Reject damaged identities, duplicate targets, missing sessions and ambiguous outcomes.
    fn validate(&self) -> Result<(), String> {
        let mut ids = HashSet::new();
        if self.targets.is_empty()
            || self.targets.iter().any(|t| {
                let valid = match (&t.story_id, &t.document_id, &t.entry_id) {
                    (Some(s), Some(d), None) => {
                        !s.is_empty() && !d.is_empty() && t.id == format!("{s}:{d}")
                    }
                    (None, None, Some(e)) => !e.is_empty() && t.id == format!("world-entry:{e}"),
                    _ => false,
                };
                !valid
                    || t.session.is_empty()
                    || !ids.insert(&t.id)
                    || (t.status != Status::Saved && t.committed_version.is_some())
            })
        {
            return Err("Incomplete Save All recovery record.".into());
        }
        Ok(())
    }

    /// Updates cannot substitute a different generation or turn an acknowledged write into a retry.
    fn follows(&self, previous: &Self) -> bool {
        self.operation == previous.operation
            && self.started == previous.started
            && previous.revision.checked_add(1) == Some(self.revision)
            && self.targets.len() == previous.targets.len()
            && self.targets.iter().zip(&previous.targets).all(|(new, old)| {
                let mut allowed = old.clone();
                if old.status == Status::Pending {
                    allowed.status = new.status;
                    allowed.committed_version.clone_from(&new.committed_version);
                }
                allowed.warning = new.warning;
                *new == allowed
            })
    }
}

/// One damaged receipt must not hide valid operations. The caller displays a separate warning.
#[derive(Default, Serialize)]
pub struct History {
    records: Vec<Receipt>,
    damaged: usize,
}

/// Use only native UUIDs as filenames. Damaged records remain on disk for manual recovery.
fn apply(dir: &Path, action: Action) -> Result<History, String> {
    let _guard = RECEIPTS.lock().map_err(|_| "Recovery records are busy.")?;
    let path = |id: Uuid| dir.join(format!("{id}.json"));
    let io = |e: std::io::Error| e.to_string();
    let changed = "This Save All record changed. Reopen the project to refresh it.";
    match action {
        Action::List => {
            if !dir.try_exists().map_err(io)? {
                return Ok(History::default());
            }
            let mut history = History::default();
            for entry in fs::read_dir(dir).map_err(io)? {
                let Ok(entry) = entry else {
                    history.damaged += 1;
                    continue;
                };
                let file = entry.path();
                if file.extension().is_none_or(|e| e != "json") {
                    continue;
                }
                // An untrusted or redirected receipt is neither opened for review nor removed.
                if !file.is_symlink() {
                    if let Ok(row) = read_json::<Receipt>(&file) {
                        if file == path(row.operation) && row.validate().is_ok() {
                            history.records.push(row);
                            continue;
                        }
                    }
                }
                history.damaged += 1;
            }
            history.records.sort_by_key(|r| r.started);
            return Ok(history);
        }
        Action::Begin { batch } => {
            batch.validate()?;
            let file = path(batch.operation);
            if batch.revision != 0
                || batch.targets.iter().any(|t| t.status != Status::Pending)
                || file.try_exists().map_err(io)?
            {
                return Err(changed.into());
            }
            fs::create_dir_all(dir).map_err(io)?;
            write_json(file, &batch)?;
        }
        Action::Update { batch } => {
            batch.validate()?;
            let file = path(batch.operation);
            if !batch.follows(&read_json(&file)?) {
                return Err(changed.into());
            }
            write_json(file, &batch)?;
        }
        Action::Dismiss { operation, revision } => {
            let file = path(operation);
            let current: Receipt = read_json(&file)?;
            if current.operation != operation || current.revision != revision {
                return Err(changed.into());
            }
            fs::remove_file(file).map_err(io)?;
        }
    }
    Ok(History::default())
}

/// Verify the live identity before creating or reviewing a private receipt. Never replay a write.
#[tauri::command]
pub async fn save_batch(app: tauri::AppHandle, request: Request) -> Result<History, String> {
    let base = match std::env::var_os("STORYWRITER_APP_DATA_DIR").filter(|s| !s.is_empty()) {
        Some(root) => PathBuf::from(root),
        None => app.path().app_local_data_dir().map_err(|_| "Cannot locate recovery storage.")?,
    };
    tauri::async_runtime::spawn_blocking(move || dispatch(&base, request))
        .await
        .map_err(|_| "Save All recovery was interrupted.".to_string())?
}

/// Resolve the bucket only after validating the workspace chosen by the writer.
fn dispatch(base: &Path, request: Request) -> Result<History, String> {
    verify_project(&request.project_path, &request.project_id, &request.resolved_root)?;
    let key =
        disk_version(&[Some(&request.project_id), Some(&request.resolved_root.to_string_lossy())]);
    apply(&base.join("save-batches").join(key), request.action)
}

#[cfg(test)]
#[path = "save_batch_tests.rs"]
mod tests;
