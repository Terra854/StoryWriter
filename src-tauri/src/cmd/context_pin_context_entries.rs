// Exposes Context pin context entries operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::context_pin_context_entries::{
    ListPinnedContextEntriesRequest, PinnedContextEntriesResponse, SetContextEntryPinRequest,
    SetContextEntryPinResponse,
};

/// Handles the list pinned context entries Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn list_pinned_context_entries(
    request: ListPinnedContextEntriesRequest,
) -> Result<PinnedContextEntriesResponse, String> {
    crate::services::context::pin_context_entries::list_pinned_context_entries(request)
}

/// Handles the set context entry pin Tauri command by validating inputs and delegating to
/// backend services.
pub fn set_context_entry_pin(
    request: SetContextEntryPinRequest,
) -> Result<SetContextEntryPinResponse, String> {
    crate::services::context::pin_context_entries::set_context_entry_pin(request)
}

/// Desktop pin changes require the entry version and project location the user saw.
#[tauri::command(rename = "set_context_entry_pin")]
pub fn set_context_entry_pin_checked(
    request: SetContextEntryPinRequest,
    guard: crate::models::document_store_edit_manuscript_text::SaveGuard,
) -> Result<crate::models::world_store_edit_world_entries::WorldTabSnapshot, String> {
    crate::services::world_store::edit_world_entries::tab::pin(
        std::path::Path::new(&request.project_path),
        &request.entry_id,
        request.pinned,
        &guard,
    )
}
