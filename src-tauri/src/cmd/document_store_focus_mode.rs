// Exposes Document store focus mode operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_focus_mode::{FocusModeRequest, FocusModeResponse};

/// Handles the focus mode status Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn focus_mode_status(request: FocusModeRequest) -> Result<FocusModeResponse, String> {
    crate::services::document_store::focus_mode::focus_mode_status(request)
}
