// Defines serialized Rust models for Timeline. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Timeline Event data across the Timeline backend boundary.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct TimelineEvent {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub project_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_date_mode")]
    pub date_mode: String,
    #[serde(default)]
    pub year: Option<i32>,
    /// Authored position within an exact year. A missing position never means zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_order: Option<i32>,
    #[serde(default)]
    pub relative_to_event_id: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

/// Carries Project Calendar data across the Timeline backend boundary.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct ProjectCalendar {
    #[serde(default = "default_era_name")]
    pub era_name: String,
    #[serde(default)]
    pub year_prefix: String,
    #[serde(default)]
    pub year_suffix: String,
    #[serde(default)]
    pub present_year: i32,
    #[serde(default)]
    pub month_names: Vec<String>,
    #[serde(default = "default_days_per_year")]
    pub days_per_year: u32,
    #[serde(default = "default_display_format")]
    pub display_format: String,
}

/// Supplies the baseline project calendar used by new or migrated projects.
impl Default for ProjectCalendar {
    /// Returns an empty common-era calendar for new project metadata.
    fn default() -> Self {
        Self {
            era_name: default_era_name(),
            year_prefix: String::new(),
            year_suffix: String::new(),
            present_year: 0,
            month_names: Vec::new(),
            days_per_year: default_days_per_year(),
            display_format: default_display_format(),
        }
    }
}

/// Implements the default era name operation for Timeline.
fn default_era_name() -> String {
    "Common Era".to_string()
}

/// Implements the default days per year operation for Timeline.
fn default_days_per_year() -> u32 {
    365
}

/// Implements the default display format operation for Timeline.
fn default_display_format() -> String {
    "year".to_string()
}

/// Implements the default date mode operation for Timeline.
fn default_date_mode() -> String {
    "exact".to_string()
}
