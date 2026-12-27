// Implements worldbuilding persistence and projections for Delete world entries. World
// documents remain editable project files while derived views are rebuilt from them.
use crate::services::document_store::trash::{select_survivor, Deletion};
use std::path::Path;

use crate::models::world_store_delete_world_entries::{
    DeleteWorldEntryRequest, DeleteWorldEntryResponse,
};
use crate::services::project_store::project_lifecycle::{now_rfc3339, read_workspace};

use super::create_world_entries::read_world_entries;

/// Protect one entry's notes, metadata and facts together with its retired ID.
pub fn delete_world_entry(
    request: DeleteWorldEntryRequest,
) -> Result<DeleteWorldEntryResponse, String> {
    let root = Path::new(&request.project_path);
    let deletion = Deletion::begin(root)?;
    let mut manifest = deletion.manifest()?;
    let entry_id = request.entry_id.trim();
    if entry_id.is_empty() || entry_id.contains(['/', '\\', ':']) {
        return Err("World entry id is required before deleting an entry.".to_string());
    }

    let entry = read_world_entries(root)?
        .into_iter()
        .find(|candidate| candidate.id == entry_id)
        .ok_or_else(|| "World entry was not found.".to_string())?;

    let mut state = deletion.session()?;
    state.open_tabs.retain(|tab| {
        tab.kind != "world_entry" || tab.entry_id.as_deref() != Some(entry.id.as_str())
    });
    if !select_survivor(&mut manifest, &mut state) && manifest.active_story_id.is_none() {
        manifest.active_document_id = None;
    }

    manifest.updated_at = now_rfc3339();
    deletion.remove("world_entry", None, entry_id, &entry.name, &manifest, &state)?;

    Ok(DeleteWorldEntryResponse { workspace: read_workspace(root)? })
}
