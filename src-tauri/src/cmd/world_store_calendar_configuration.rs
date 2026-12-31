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

/// Keep the direct native API for internal callers. Desktop edits require a reviewed guard.
pub fn update_calendar_configuration(
    request: UpdateCalendarConfigurationRequest,
) -> Result<CalendarConfigurationResponse, String> {
    crate::services::world_store::calendar_configuration::update_calendar_configuration(request)
}

/// Bind the desktop mutation to the project and file version shown to the author.
#[tauri::command(rename = "update_calendar_configuration")]
pub fn update_calendar_configuration_checked(
    request: UpdateCalendarConfigurationRequest,
    guard: crate::models::document_store_edit_manuscript_text::SaveGuard,
) -> Result<CalendarConfigurationResponse, String> {
    crate::services::world_store::calendar_configuration::update_calendar_configuration_guarded(
        request,
        Some(&guard),
    )
}
