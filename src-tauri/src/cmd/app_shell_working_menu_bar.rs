// Exposes App shell working menu bar operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::app_shell_working_menu_bar::{WorkingMenuBarRequest, WorkingMenuBarStatus};

/// Handles the working menu bar status Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn working_menu_bar_status(
    request: WorkingMenuBarRequest,
) -> Result<WorkingMenuBarStatus, String> {
    Ok(crate::services::app_shell::working_menu_bar::working_menu_bar_status(request))
}
