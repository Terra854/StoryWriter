// Exposes World store create world entries operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::world_store_create_world_entries::{
    CreateWorldEntryRequest, WorldEntryResponse,
};

/// Keep the direct native API for internal callers. Desktop edits require a reviewed guard.
pub fn create_world_entry(request: CreateWorldEntryRequest) -> Result<WorldEntryResponse, String> {
    crate::services::world_store::create_world_entries::create_world_entry(request)
}

/// Bind the desktop mutation to the project and file version shown to the author.
#[tauri::command(rename = "create_world_entry")]
pub fn create_world_entry_checked(
    request: CreateWorldEntryRequest,
    guard: crate::models::document_store_edit_manuscript_text::SaveGuard,
) -> Result<WorldEntryResponse, String> {
    crate::services::world_store::create_world_entries::create_world_entry_guarded(
        request,
        "",
        Some(&guard),
    )
}
