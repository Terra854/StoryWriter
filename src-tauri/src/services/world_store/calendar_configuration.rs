// Implements worldbuilding persistence and projections for Calendar configuration. World
// documents remain editable project files while derived views are rebuilt from them.
use std::path::{Path, PathBuf};

use crate::models::timeline::ProjectCalendar;
use crate::models::world_store_calendar_configuration::{
    CalendarConfigurationRequest, CalendarConfigurationResponse, UpdateCalendarConfigurationRequest,
};
use crate::services::project_store::json_store::{read_json, write_json};
use crate::services::project_store::project_lifecycle::read_workspace;

/// Implements the get calendar configuration operation for Calendar configuration.
pub fn get_calendar_configuration(
    request: CalendarConfigurationRequest,
) -> Result<CalendarConfigurationResponse, String> {
    let root = Path::new(&request.project_path);
    let calendar = read_calendar(root)?;
    let display_label = format_year_label(calendar.present_year, &calendar);
    let workspace = read_workspace(root)?;
    Ok(CalendarConfigurationResponse { calendar, display_label, workspace })
}

/// Implements the update calendar configuration operation for Calendar configuration.
pub fn update_calendar_configuration(
    request: UpdateCalendarConfigurationRequest,
) -> Result<CalendarConfigurationResponse, String> {
    let root = Path::new(&request.project_path);
    let calendar = normalize_calendar(request.calendar);
    write_json(calendar_path(root), &calendar)?;
    let display_label = format_year_label(calendar.present_year, &calendar);
    let workspace = read_workspace(root)?;
    Ok(CalendarConfigurationResponse { calendar, display_label, workspace })
}

/// Implements the read calendar operation for Calendar configuration.
pub fn read_calendar(root: impl AsRef<Path>) -> Result<ProjectCalendar, String> {
    let root = root.as_ref();
    let path = calendar_path(root);
    if !path.exists() {
        let calendar = ProjectCalendar::default();
        write_json(&path, &calendar)?;
        return Ok(calendar);
    }

    let calendar: ProjectCalendar = read_json(&path)?;
    Ok(normalize_calendar(calendar))
}

/// Implements the normalize calendar operation for Calendar configuration.
pub fn normalize_calendar(mut calendar: ProjectCalendar) -> ProjectCalendar {
    calendar.era_name = blank_to_default(calendar.era_name, "Common Era");
    calendar.year_prefix = calendar.year_prefix.trim().to_string();
    calendar.year_suffix = calendar.year_suffix.trim().to_string();
    calendar.display_format = blank_to_default(calendar.display_format, "year");
    if calendar.days_per_year == 0 {
        calendar.days_per_year = 365;
    }
    calendar.month_names = calendar
        .month_names
        .into_iter()
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .collect();
    calendar
}

/// Implements the format year label operation for Calendar configuration.
pub fn format_year_label(year: i32, calendar: &ProjectCalendar) -> String {
    let label = [calendar.year_prefix.as_str(), &year.to_string(), calendar.year_suffix.as_str()]
        .into_iter()
        .filter(|part| !part.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if label.trim().is_empty() {
        year.to_string()
    } else {
        label
    }
}

/// Implements the calendar path operation for Calendar configuration.
fn calendar_path(root: impl AsRef<Path>) -> PathBuf {
    root.as_ref().join("calendar.json")
}

/// Implements the blank to default operation for Calendar configuration.
fn blank_to_default(value: String, fallback: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}
