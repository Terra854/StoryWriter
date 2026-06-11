// Exposes Settings operations as Tauri commands. Command functions deserialize renderer
// payloads, delegate to services, and return frontend-safe errors.
use crate::models::settings::{Settings, SettingsResponse};

/// Handles the get settings Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn get_settings() -> Result<SettingsResponse, String> {
    crate::services::settings::get_settings()
}

/// Handles the update settings Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn update_settings(settings: Settings) -> Result<SettingsResponse, String> {
    crate::services::settings::update_settings(settings)
}

/// Handles the reset settings group Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn reset_settings_group(group: String) -> Result<SettingsResponse, String> {
    crate::services::settings::reset_settings_group(&group)
}
