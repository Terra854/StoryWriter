// Implements worldbuilding persistence and projections for Delete world entries. World
// documents remain editable project files while derived views are rebuilt from them.
use std::fs;
use std::path::Path;

use crate::models::world_store_delete_world_entries::{
    DeleteWorldEntryRequest, DeleteWorldEntryResponse,
};
use crate::services::project_store::manifest_repository::{read_manifest, write_manifest};
use crate::services::project_store::path_safety::join_project_path;
use crate::services::project_store::project_lifecycle::{
    now_rfc3339, read_workspace, read_workspace_state, write_workspace_state,
};

use super::create_world_entries::read_world_entries;

/// Implements the delete world entry operation for Delete world entries.
pub fn delete_world_entry(
    request: DeleteWorldEntryRequest,
) -> Result<DeleteWorldEntryResponse, String> {
    let root = Path::new(&request.project_path);
    let mut manifest = read_manifest(root)?;
    let _lock = crate::services::project_store::atomic_write::SaveTransaction::begin(root)?;
    let entry_id = request.entry_id.trim();
    if entry_id.is_empty() || entry_id.contains(['/', '\\', ':']) {
        return Err("World entry id is required before deleting an entry.".to_string());
    }

    let entry = read_world_entries(root)?
        .into_iter()
        .find(|candidate| candidate.id == entry_id)
        .ok_or_else(|| "World entry was not found.".to_string())?;

    // Write the tombstone first. A crash here only reserves an ID still owned by this entry.
    let mut retired = super::create_world_entries::retired_ids(root)?;
    retired.insert(entry.id.clone());
    crate::services::project_store::atomic_write::write_atomic(
        root.join("world/retired-entry-ids.json"),
        &serde_json::to_vec(&retired).map_err(|err| err.to_string())?,
    )?;
    remove_if_exists(root.join("world").join("entries").join(format!("{}.json", entry.id)))?;
    remove_if_exists(root.join("world").join("entries").join(format!("{}.facts.jsonl", entry.id)))?;
    remove_if_exists(join_project_path(root, &entry.notes_path)?)?;

    let deleted_tab_id = format!("world-entry:{}", entry.id);
    let mut state = read_workspace_state(root)?;
    state.open_tabs.retain(|tab| tab.entry_id.as_deref() != Some(entry.id.as_str()));
    state.active_tab_id = state.active_tab_id.filter(|active| active != &deleted_tab_id);
    if state.active_tab_id.is_none() {
        state.active_tab_id = state.open_tabs.first().and_then(tab_id);
    }

    if let Some(active_tab_id) = state.active_tab_id.as_deref() {
        if let Some(tab) =
            state.open_tabs.iter().find(|tab| tab_id(tab).as_deref() == Some(active_tab_id))
        {
            if tab.kind == "manuscript" {
                manifest.active_story_id = Some(tab.story_id.clone());
                manifest.active_document_id = Some(tab.document_id.clone());
            } else {
                manifest.active_story_id = None;
                manifest.active_document_id = None;
            }
        }
    } else if manifest.active_story_id.is_none() {
        manifest.active_document_id = None;
    }

    manifest.updated_at = now_rfc3339();
    write_workspace_state(root, &state)?;
    write_manifest(root, &manifest)?;

    Ok(DeleteWorldEntryResponse { workspace: read_workspace(root)? })
}

/// Implements the remove if exists operation for Delete world entries.
fn remove_if_exists(path: impl AsRef<Path>) -> Result<(), String> {
    let path = path.as_ref();
    if path.exists() {
        fs::remove_file(path).map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Implements the tab id operation for Delete world entries.
fn tab_id(
    tab: &crate::services::project_store::workspace_state::WorkspaceStateTab,
) -> Option<String> {
    if tab.kind == "world_entry" {
        return tab.entry_id.as_deref().map(|entry_id| format!("world-entry:{entry_id}"));
    }
    Some(format!("{}:{}", tab.story_id, tab.document_id))
}
