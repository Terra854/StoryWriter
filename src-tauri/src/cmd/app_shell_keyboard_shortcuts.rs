// Exposes App shell keyboard shortcuts operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::app_shell_keyboard_shortcuts::{
    KeyboardShortcutsRequest, KeyboardShortcutsResponse,
};

/// Handles the keyboard shortcuts status Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn keyboard_shortcuts_status(
    request: KeyboardShortcutsRequest,
) -> Result<KeyboardShortcutsResponse, String> {
    Ok(crate::services::app_shell::keyboard_shortcuts::keyboard_shortcuts_status(request))
}
