// Exposes Document store outline navigation operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_outline_navigation::{
    OutlineNavigationRequest, OutlineNavigationResponse,
};

/// Handles the outline navigation Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn outline_navigation(
    request: OutlineNavigationRequest,
) -> Result<OutlineNavigationResponse, String> {
    crate::services::document_store::outline_navigation::outline_navigation(request)
}
