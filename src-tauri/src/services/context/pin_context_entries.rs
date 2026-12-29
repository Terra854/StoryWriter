// Implements context-selection behavior for Pin context entries. These services decide which
// project documents are included while keeping selection traceable.
use std::path::Path;

use crate::models::context_pin_context_entries::{
    ListPinnedContextEntriesRequest, PinnedContextEntriesResponse, SetContextEntryPinRequest,
    SetContextEntryPinResponse,
};
use crate::models::document_store_edit_manuscript_text::SaveGuard;
use crate::models::world_entry::WorldEntry;
use crate::models::world_store_edit_world_entries::ReadWorldEntryRequest;
use crate::services::project_store::manifest_repository::read_manifest;
use crate::services::project_store::project_lifecycle;
use crate::services::world_store::create_world_entries::read_world_entries;
use crate::services::world_store::edit_world_entries::tab;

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
    // Compatibility API projects the workspace before publication, so failures cannot
    // turn an already committed pin into an apparent save error.
    let mut workspace = project_lifecycle::read_workspace(root)?;
    let mut guard = SaveGuard {
        expected_project_id: Some(workspace.project_id.clone()),
        expected_root: Some(workspace.resolved_root.clone()),
        ..Default::default()
    };
    let before = tab::read_world_tab(
        ReadWorldEntryRequest {
            project_path: request.project_path.clone(),
            entry_id: request.entry_id.clone(),
        },
        &guard,
        None,
    )?;
    guard.expected_disk_version = Some(before.disk_version);
    let entry = tab::pin(root, &request.entry_id, request.pinned, &guard)?.entry;
    if let Some(row) = workspace.world_entries.iter_mut().find(|row| row.id == entry.id) {
        *row = entry.clone();
    }
    let pinned_entries: Vec<_> =
        workspace.world_entries.iter().filter(|row| row.pinned).cloned().collect();
    let context_candidates = project_pinned_context_entries(&pinned_entries);

    Ok(SetContextEntryPinResponse { entry, pinned_entries, context_candidates, workspace })
}

/// Implements the pinned entries operation for Pin context entries.
fn pinned_entries(root: &Path) -> Result<Vec<WorldEntry>, String> {
    Ok(read_world_entries(root)?.into_iter().filter(|entry| entry.pinned).collect())
}
