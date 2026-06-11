// Exposes Document store unsaved change indicators operations as Tauri commands. Command
// functions deserialize renderer payloads, delegate to services, and return frontend-safe
// errors.
use crate::models::document_store_unsaved_change_indicators::{
    UnsavedChangeIndicatorRequest, UnsavedChangeIndicatorResponse,
};

/// Handles the unsaved change indicator status Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn unsaved_change_indicator_status(
    request: UnsavedChangeIndicatorRequest,
) -> Result<UnsavedChangeIndicatorResponse, String> {
    crate::services::document_store::unsaved_change_indicators::unsaved_change_indicator_status(
        request,
    )
}
