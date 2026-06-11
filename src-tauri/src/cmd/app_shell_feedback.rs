// Exposes App shell feedback operations as Tauri commands. Command functions deserialize
// renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::app_shell_feedback::{FeedbackEventRequest, FeedbackEventResponse};

/// Handles the feedback event status Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn feedback_event_status(
    request: FeedbackEventRequest,
) -> Result<FeedbackEventResponse, String> {
    Ok(crate::services::app_shell::feedback::feedback_event_status(request))
}
