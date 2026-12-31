// Implements worldbuilding persistence and projections for Calendar configuration. World
// documents remain editable project files while derived views are rebuilt from them.
use std::path::{Path, PathBuf};

use super::library_guard;
use crate::models::document_store_edit_manuscript_text::SaveGuard;
use crate::models::timeline::ProjectCalendar;
use crate::models::world_store_calendar_configuration::{
    CalendarConfigurationRequest, CalendarConfigurationResponse, UpdateCalendarConfigurationRequest,
};
use crate::services::document_store::structural::pretty;
use crate::services::project_store::atomic_write::disk_version;
use crate::services::project_store::project_lifecycle::read_workspace;

/// Implements the get calendar configuration operation for Calendar configuration.
pub fn get_calendar_configuration(
    request: CalendarConfigurationRequest,
) -> Result<CalendarConfigurationResponse, String> {
    let root = Path::new(&request.project_path);
    let workspace = read_workspace(root)?;
    let calendar = workspace.calendar.clone();
    let display_label = format_year_label(calendar.present_year, &calendar);
    Ok(CalendarConfigurationResponse { calendar, display_label, workspace })
}

/// Implements the update calendar configuration operation for Calendar configuration.
pub fn update_calendar_configuration(
    request: UpdateCalendarConfigurationRequest,
) -> Result<CalendarConfigurationResponse, String> {
    update_calendar_configuration_guarded(request, None)
}

/// Publish the reviewed calendar and retain any project-specific extension fields.
pub(crate) fn update_calendar_configuration_guarded(
    request: UpdateCalendarConfigurationRequest,
    guard: Option<&SaveGuard>,
) -> Result<CalendarConfigurationResponse, String> {
    let root = Path::new(&request.project_path);
    let mut tx = library_guard::begin(root, guard)?;
    let (_, raw) = calendar_snapshot(root)?;
    library_guard::check(guard, raw.as_deref())?;
    let mut workspace = read_workspace(root)?;
    let calendar = normalize_calendar(request.calendar);
    let mut value: serde_json::Value =
        serde_json::from_str(raw.as_deref().unwrap_or("{}")).map_err(|e| e.to_string())?;
    let fields = serde_json::to_value(&calendar).map_err(|e| e.to_string())?;
    value
        .as_object_mut()
        .ok_or("Invalid calendar.")?
        .extend(fields.as_object().ok_or("Invalid calendar fields.")?.clone());
    let bytes = pretty(&value)?;
    workspace.calendar_version = disk_version(&[Some(&bytes)]);
    workspace.calendar = calendar.clone();
    tx.stage(&calendar_path(root), raw, bytes)?;
    tx.commit()?;
    let display_label = format_year_label(calendar.present_year, &calendar);
    Ok(CalendarConfigurationResponse { calendar, display_label, workspace })
}

/// Implements the read calendar operation for Calendar configuration.
pub fn read_calendar(root: impl AsRef<Path>) -> Result<ProjectCalendar, String> {
    Ok(calendar_snapshot(root.as_ref())?.0)
}

/// Missing configuration is an in-memory default with a distinct absent-file version.
pub(crate) fn calendar_snapshot(root: &Path) -> Result<(ProjectCalendar, Option<String>), String> {
    let raw = library_guard::read(root, "calendar.json")?;
    let calendar = match raw.as_deref() {
        None => ProjectCalendar::default(),
        Some(bytes) if bytes.trim_start().starts_with('{') => {
            serde_json::from_str(bytes).map_err(|e| e.to_string())?
        }
        _ => return Err("Invalid calendar. Repair calendar.json before editing.".into()),
    };
    Ok((normalize_calendar(calendar), raw))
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
