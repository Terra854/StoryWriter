// Implements context-selection behavior for Pin context entries. These services decide which
// project documents are included while keeping selection traceable.
use std::path::{Path, PathBuf};

use crate::models::context_pin_context_entries::{
    ListPinnedContextEntriesRequest, PinnedContextEntriesResponse, SetContextEntryPinRequest,
    SetContextEntryPinResponse,
};
use crate::models::world_entry::WorldEntry;
use crate::services::project_store::json_store::{read_json, write_json};
use crate::services::project_store::manifest_repository::read_manifest;
use crate::services::project_store::project_lifecycle;
use crate::services::world_store::create_world_entries::read_world_entries;

use super::pin_context_entries_projection::project_pinned_context_entries;

/// Implements the list pinned context entries operation for Pin context entries.
pub fn list_pinned_context_entries(
    request: ListPinnedContextEntriesRequest,
) -> Result<PinnedContextEntriesResponse, String> {
    let root = Path::new(&request.project_path);
    read_manifest(root)?;
    let pinned_entries = pinned_entries(root)?;
    let context_candidates = project_pinned_context_entries(&pinned_entries);

    Ok(PinnedContextEntriesResponse {
        pinned_entries,
        context_candidates,
        workspace: project_lifecycle::read_workspace(root)?,
    })
}

/// Implements the set context entry pin operation for Pin context entries.
pub fn set_context_entry_pin(
    request: SetContextEntryPinRequest,
) -> Result<SetContextEntryPinResponse, String> {
    let root = Path::new(&request.project_path);
    read_manifest(root)?;
    let mut entry = find_world_entry(root, &request.entry_id)?;
    entry.pinned = request.pinned;
    write_json(entry_path(root, &entry.id), &entry)?;

    let pinned_entries = pinned_entries(root)?;
    let context_candidates = project_pinned_context_entries(&pinned_entries);

    Ok(SetContextEntryPinResponse {
        entry,
        pinned_entries,
        context_candidates,
        workspace: project_lifecycle::read_workspace(root)?,
    })
}

/// Implements the pinned entries operation for Pin context entries.
fn pinned_entries(root: &Path) -> Result<Vec<WorldEntry>, String> {
    Ok(read_world_entries(root)?.into_iter().filter(|entry| entry.pinned).collect())
}

/// Implements the find world entry operation for Pin context entries.
fn find_world_entry(root: &Path, entry_id: &str) -> Result<WorldEntry, String> {
    let entry_id = required_entry_id(entry_id)?;
    read_json::<WorldEntry>(entry_path(root, &entry_id)).or_else(|_| {
        read_world_entries(root)?.into_iter().find(|entry| entry.id == entry_id).ok_or_else(|| {
            "Choose an existing world entry before updating context pins.".to_string()
        })
    })
}

/// Implements the entry path operation for Pin context entries.
fn entry_path(root: &Path, entry_id: &str) -> PathBuf {
    root.join("world").join("entries").join(format!("{entry_id}.json"))
}

/// Implements the required entry id operation for Pin context entries.
fn required_entry_id(entry_id: &str) -> Result<String, String> {
    let trimmed = entry_id.trim();
    if trimmed.is_empty() {
        Err("World entry id is required before updating context pins.".to_string())
    } else {
        Ok(trimmed.to_string())
    }
}
