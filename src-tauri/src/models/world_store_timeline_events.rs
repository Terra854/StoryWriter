// Defines serialized Rust models for World store timeline events. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::project_workspace::ProjectWorkspace;
use crate::models::timeline::TimelineEvent;

/// Carries Timeline Events Request data across the World store timeline events backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TimelineEventsRequest {
    pub project_path: String,
}

/// Carries Create Timeline Event Request data across the World store timeline events backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateTimelineEventRequest {
    pub project_path: String,
    pub title: String,
    pub description: String,
    pub date_mode: String,
    pub year: Option<i32>,
    /// Authored position within an exact year. A missing position never means zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_order: Option<i32>,
    pub relative_to_event_id: Option<String>,
    pub tags: Vec<String>,
}

/// Carries Update Timeline Event Request data across the World store timeline events backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateTimelineEventRequest {
    pub project_path: String,
    pub event: TimelineEvent,
}

/// Carries Delete Timeline Event Request data across the World store timeline events backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteTimelineEventRequest {
    pub project_path: String,
    pub event_id: String,
}

/// Carries Timeline Events Response data across the World store timeline events backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TimelineEventsResponse {
    /// Preserve malformed legacy event rows while surfacing broken dependencies.
    #[serde(default)]
    pub diagnostics: Vec<String>,
    pub events: Vec<TimelineEvent>,
    pub workspace: ProjectWorkspace,
}
