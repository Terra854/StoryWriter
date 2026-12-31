// Exposes World store delete world entries operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::world_store_delete_world_entries::{
    DeleteWorldEntryRequest, DeleteWorldEntryResponse,
};

/// Keep the direct native API for internal callers. Desktop edits require a reviewed guard.
pub fn delete_world_entry(
    request: DeleteWorldEntryRequest,
) -> Result<DeleteWorldEntryResponse, String> {
    crate::services::world_store::delete_world_entries::delete_world_entry(request)
}

/// Bind the desktop mutation to the project and file version shown to the author.
#[tauri::command(rename = "delete_world_entry")]
pub fn delete_world_entry_checked(
    request: DeleteWorldEntryRequest,
    guard: crate::models::document_store_edit_manuscript_text::SaveGuard,
) -> Result<DeleteWorldEntryResponse, String> {
    crate::services::world_store::delete_world_entries::delete_world_entry_guarded(
        request,
        Some(&guard),
    )
}
