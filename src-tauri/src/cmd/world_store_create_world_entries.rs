// Exposes World store create world entries operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::world_store_create_world_entries::{
    CreateWorldEntryRequest, WorldEntryResponse,
};

/// Handles the create world entry Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn create_world_entry(request: CreateWorldEntryRequest) -> Result<WorldEntryResponse, String> {
    crate::services::world_store::create_world_entries::create_world_entry(request)
}
