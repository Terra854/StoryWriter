// Implements worldbuilding persistence and projections for Timeline events projection. World
// documents remain editable project files while derived views are rebuilt from them.
use crate::models::timeline::{ProjectCalendar, TimelineEvent};

use super::calendar_configuration::format_year_label;

/// Implements the timeline event label operation for Timeline events projection.
pub fn timeline_event_label(event: &TimelineEvent, calendar: &ProjectCalendar) -> String {
    match event.year {
        Some(year) => format!("{} · {}", format_year_label(year, calendar), event.title),
        None => format!("{} · {}", event.date_mode, event.title),
    }
}
