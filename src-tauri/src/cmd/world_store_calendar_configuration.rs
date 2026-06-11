// Exposes World store calendar configuration operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::world_store_calendar_configuration::{
    CalendarConfigurationRequest, CalendarConfigurationResponse, UpdateCalendarConfigurationRequest,
};

/// Handles the get calendar configuration Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn get_calendar_configuration(
    request: CalendarConfigurationRequest,
) -> Result<CalendarConfigurationResponse, String> {
    crate::services::world_store::calendar_configuration::get_calendar_configuration(request)
}

/// Handles the update calendar configuration Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn update_calendar_configuration(
    request: UpdateCalendarConfigurationRequest,
) -> Result<CalendarConfigurationResponse, String> {
    crate::services::world_store::calendar_configuration::update_calendar_configuration(request)
}
