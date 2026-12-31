// Implements worldbuilding persistence and projections for Delete world entries. World
// documents remain editable project files while derived views are rebuilt from them.
use crate::services::document_store::trash::{select_survivor, Deletion};
use std::path::Path;

use crate::models::world_store_delete_world_entries::{
    DeleteWorldEntryRequest, DeleteWorldEntryResponse,
};
use crate::services::project_store::project_lifecycle::{now_rfc3339, read_workspace};

use super::create_world_entries::verified_entries;
use crate::models::document_store_edit_manuscript_text::SaveGuard;

/// Protect one entry's notes, metadata and facts together with its retired ID.
pub fn delete_world_entry(
    request: DeleteWorldEntryRequest,
) -> Result<DeleteWorldEntryResponse, String> {
    delete_world_entry_guarded(request, None)
}

/// Validate the author's original project and entry fingerprint under the deletion lock.
pub(crate) fn delete_world_entry_guarded(
    request: DeleteWorldEntryRequest,
    guard: Option<&SaveGuard>,
) -> Result<DeleteWorldEntryResponse, String> {
    let root = Path::new(&request.project_path);
    let deletion = match guard {
        Some(guard) => Deletion::begin_reviewed_world(root, guard)?,
        None => Deletion::begin(root)?,
    };
    let mut manifest = deletion.manifest()?;
    let entry_id = request.entry_id.trim();
    if entry_id.is_empty() || entry_id.contains(['/', '\\', ':']) {
        return Err("World entry id is required before deleting an entry.".to_string());
    }

    let entry = verified_entries(root, &manifest.id)?
        .into_iter()
        .find(|candidate| candidate.id == entry_id)
        .ok_or_else(|| "World entry was not found.".to_string())?;

    // Fail before archiving if the shell could not project a valid workspace.
    let mut workspace = read_workspace(root)?;
    let mut state = deletion.session()?;
    state.open_tabs.retain(|tab| {
        tab.kind != "world_entry" || tab.entry_id.as_deref() != Some(entry.id.as_str())
    });
    if !select_survivor(&mut manifest, &mut state) && manifest.active_story_id.is_none() {
        manifest.active_document_id = None;
    }

    manifest.updated_at = now_rfc3339();
    deletion.remove("world_entry", None, entry_id, &entry.name, &manifest, &state)?;

    // An unrelated external edit after commit must not turn a successful delete into a retry.
    workspace.world_entries.retain(|row| row.id != entry_id);
    workspace.open_tabs.retain(|tab| tab.entry_id.as_deref() != Some(entry_id));
    workspace.active_tab_id = state.active_tab_id;
    workspace.active_story_id = manifest.active_story_id;
    workspace.active_document_id = manifest.active_document_id;
    Ok(DeleteWorldEntryResponse { workspace: read_workspace(root).unwrap_or(workspace) })
}
