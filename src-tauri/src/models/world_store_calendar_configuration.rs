// Defines serialized Rust models for World store calendar configuration. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::project_workspace::ProjectWorkspace;
use crate::models::timeline::ProjectCalendar;

/// Carries Calendar Configuration Request data across the World store calendar configuration
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CalendarConfigurationRequest {
    pub project_path: String,
}

/// Carries Update Calendar Configuration Request data across the World store calendar
/// configuration backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateCalendarConfigurationRequest {
    pub project_path: String,
    pub calendar: ProjectCalendar,
}

/// Carries Calendar Configuration Response data across the World store calendar configuration
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CalendarConfigurationResponse {
    pub calendar: ProjectCalendar,
    pub display_label: String,
    pub workspace: ProjectWorkspace,
}
