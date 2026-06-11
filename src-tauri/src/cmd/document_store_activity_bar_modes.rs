// Exposes Document store activity bar modes operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_activity_bar_modes::{
    ActivityBarModesRequest, ActivityBarModesResponse,
};

/// Handles the activity bar modes Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn activity_bar_modes(
    request: ActivityBarModesRequest,
) -> Result<ActivityBarModesResponse, String> {
    crate::services::document_store::activity_bar_modes::activity_bar_modes(request)
}
