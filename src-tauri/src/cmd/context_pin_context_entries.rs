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
#[tauri::command]
pub fn set_context_entry_pin(
    request: SetContextEntryPinRequest,
) -> Result<SetContextEntryPinResponse, String> {
    crate::services::context::pin_context_entries::set_context_entry_pin(request)
}
