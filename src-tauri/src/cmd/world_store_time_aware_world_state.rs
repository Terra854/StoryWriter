// Exposes World store time aware world state operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::world_store_time_aware_world_state::{
    TimeAwareWorldStateRequest, TimeAwareWorldStateResponse,
};

/// Handles the time aware world state Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn time_aware_world_state(
    request: TimeAwareWorldStateRequest,
) -> Result<TimeAwareWorldStateResponse, String> {
    crate::services::world_store::time_aware_world_state::time_aware_world_state(request)
}
