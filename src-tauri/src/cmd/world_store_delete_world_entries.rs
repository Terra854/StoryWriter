// Exposes World store delete world entries operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::world_store_delete_world_entries::{
    DeleteWorldEntryRequest, DeleteWorldEntryResponse,
};

/// Handles the delete world entry Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn delete_world_entry(
    request: DeleteWorldEntryRequest,
) -> Result<DeleteWorldEntryResponse, String> {
    crate::services::world_store::delete_world_entries::delete_world_entry(request)
}
