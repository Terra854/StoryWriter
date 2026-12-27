//! Shared structural publication helpers. All callers hold the editor save transaction.
use crate::models::project_manifest::ProjectManifest;
use crate::services::project_store::{
    atomic_write::SaveTransaction, manifest_repository::manifest_path,
};
use serde::Serialize;
use serde_json::Value;
use std::{fs, path::Path};

/// Keep unknown project fields intact when changing focus or timestamps.
pub(super) fn manifest(root: &Path) -> Result<(ProjectManifest, String), String> {
    let raw = fs::read_to_string(manifest_path(root)).map_err(|e| e.to_string())?;
    let parsed = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    Ok((parsed, raw))
}

/// Replace only fields the structural action owns, including inside newer project files.
pub(super) fn merged(raw: &str, changes: Value) -> Result<String, String> {
    let mut data: Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    data.as_object_mut()
        .ok_or("Invalid project metadata.")?
        .extend(changes.as_object().ok_or("Invalid structural update.")?.clone());
    pretty(&data)
}

/// Preserve the existing newline convention for generated JSON files.
pub(crate) fn pretty(value: &impl Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(value).map(|s| format!("{s}\n")).map_err(|e| e.to_string())
}

/// The active target and all new sources are recovered as one journaled change.
pub(super) fn stage_manifest(
    tx: &mut SaveTransaction<'_>,
    root: &Path,
    raw: String,
    manifest: &ProjectManifest,
) -> Result<(), String> {
    let after = merged(
        &raw,
        serde_json::json!({"updated_at":manifest.updated_at,"active_story_id":manifest.active_story_id,"active_document_id":manifest.active_document_id}),
    )?;
    tx.stage(&manifest_path(root), Some(raw), after)
}

/// Dangling links and inaccessible paths cannot be treated as unused IDs.
pub(crate) fn occupied(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("Cannot check prospective source file: {e}")),
    }
}

/// Reject a redirected parent before creating any new folders beneath it.
pub(crate) fn ensure_folder(root: &Path, relative: &Path) -> Result<(), String> {
    let base = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let mut path = base.clone();
    for part in
        crate::services::project_store::path_safety::normalize_project_relative(relative)?.iter()
    {
        path.push(part);
        if !occupied(&path)? {
            fs::create_dir(&path).map_err(|e| e.to_string())?;
        }
        if !path.is_dir() || fs::canonicalize(&path).map_err(|e| e.to_string())? != path {
            return Err("Unexpected project directory or link.".into());
        }
    }
    Ok(())
}
