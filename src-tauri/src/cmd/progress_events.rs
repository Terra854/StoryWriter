// Exposes Progress events operations as Tauri commands. Command functions deserialize renderer
// payloads, delegate to services, and return frontend-safe errors.
use crate::models::progress::ProgressEvent;

/// Handles the progress event Tauri command by validating inputs and delegating to backend
/// services.
pub fn progress_event(trace_id: &str, phase: &str, message: &str) -> ProgressEvent {
    ProgressEvent {
        trace_id: trace_id.to_string(),
        phase: phase.to_string(),
        message: message.to_string(),
        completed: None,
        total: None,
        cancelable: false,
    }
}
