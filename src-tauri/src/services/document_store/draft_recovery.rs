//! Recover unsaved editor snapshots by project and tab, separate from logs and project exports.
use crate::services::project_store::atomic_write::{disk_version, read_optional, write_atomic};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

/// Preserve edited text, identity, provenance and the last known disk precondition together.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditorDraft {
    pub id: String,
    pub title: String,
    pub content: String,
    pub disk_version: Option<String>,
    pub revision_source: Option<String>,
    pub revision_summary: Option<String>,
}

/// Prefer per-user storage, avoiding shared temporary directories for unpublished work.
fn directory() -> Result<PathBuf, String> {
    ["STORYWRITER_APP_DATA_DIR", "LOCALAPPDATA", "HOME", "USERPROFILE"]
        .into_iter()
        .find_map(|key| std::env::var_os(key).filter(|s| !s.is_empty()))
        .map(|root| PathBuf::from(root).join(".storywriter/editor-recovery"))
        .ok_or_else(|| "No private storage available for editor recovery.".into())
}

/// No caller-supplied paths are opened. A stable opaque key identifies the private recovery file.
pub fn recover(
    project_path: &str,
    action: &str,
    draft: EditorDraft,
) -> Result<Option<EditorDraft>, String> {
    if draft.id.trim().is_empty() || project_path.trim().is_empty() {
        return Err("Missing editor recovery identity.".into());
    }
    let key = disk_version(&[Some(project_path), Some(&draft.id)]);
    let directory = directory()?;
    let path = directory.join(format!("{key}.json"));
    match action {
        "read" => read_optional(&path)?
            .map(|raw| {
                let result: EditorDraft =
                    serde_json::from_str(&raw).map_err(|_| "Damaged editor recovery data.")?;
                if result.id != draft.id {
                    return Err("Recovery target mismatch.".to_string());
                }
                Ok(result)
            })
            .transpose(),
        "write" => {
            fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&directory, fs::Permissions::from_mode(0o700))
                    .map_err(|e| e.to_string())?;
            }
            write_atomic(path, &serde_json::to_vec(&draft).map_err(|e| e.to_string())?)?;
            Ok(None)
        }
        "clear" => {
            if let Err(error) = fs::remove_file(path) {
                if error.kind() != std::io::ErrorKind::NotFound {
                    return Err(error.to_string());
                }
            }
            Ok(None)
        }
        _ => Err("Unknown editor recovery operation.".into()),
    }
}
