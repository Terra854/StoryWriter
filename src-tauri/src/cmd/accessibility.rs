// Exposes Accessibility operations as Tauri commands. Command functions deserialize renderer
// payloads, delegate to services, and return frontend-safe errors.
use crate::models::accessibility::AccessibilityBasicsResponse;

/// Handles the accessibility basics status Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn accessibility_basics_status() -> AccessibilityBasicsResponse {
    crate::services::accessibility::basics::accessibility_basics_status()
}
