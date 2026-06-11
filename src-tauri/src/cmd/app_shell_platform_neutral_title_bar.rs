// Exposes App shell platform neutral title bar operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::app_shell_platform_neutral_title_bar::PlatformTitleBarStatus;

/// Handles the platform neutral title bar status Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn platform_neutral_title_bar_status() -> Result<PlatformTitleBarStatus, String> {
    Ok(crate::services::app_shell::title_bar::platform_title_bar_status())
}
