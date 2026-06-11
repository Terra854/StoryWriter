// Exposes Document store close project safely operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_close_project_safely::{
    CloseProjectSafetyRequest, CloseProjectSafetyResponse,
};

/// Handles the close project safety status Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn close_project_safety_status(
    request: CloseProjectSafetyRequest,
) -> Result<CloseProjectSafetyResponse, String> {
    crate::services::document_store::close_project_safely::close_project_safety_status(request)
}
