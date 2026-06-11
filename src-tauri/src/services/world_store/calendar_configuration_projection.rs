// Implements worldbuilding persistence and projections for Calendar configuration projection.
// World documents remain editable project files while derived views are rebuilt from them.
use crate::models::timeline::ProjectCalendar;

use super::calendar_configuration::format_year_label;

/// Implements the calendar projection label operation for Calendar configuration projection.
pub fn calendar_projection_label(calendar: &ProjectCalendar) -> String {
    format!(
        "{} · now {} · {} days/year",
        calendar.era_name,
        format_year_label(calendar.present_year, calendar),
        calendar.days_per_year
    )
}
