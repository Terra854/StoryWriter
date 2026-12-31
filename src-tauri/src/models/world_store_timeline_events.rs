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
    pub project_id: String,
    pub resolved_root: String,
}

/// Capture the precise physical owner used by this workspace snapshot.
impl From<&ProjectWorkspace> for TimelineEventsRequest {
    fn from(workspace: &ProjectWorkspace) -> Self {
        Self {
            project_path: workspace.root_path.clone(),
            project_id: workspace.project_id.clone(),
            resolved_root: workspace.resolved_root.clone(),
        }
    }
}

/// Carries Create Timeline Event Request data across the World store timeline events backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateTimelineEventRequest {
    #[serde(flatten)]
    pub owner: TimelineEventsRequest,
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
    #[serde(flatten)]
    pub owner: TimelineEventsRequest,
    /// Snapshot captured before editing, independent of the user's proposed fields.
    pub reviewed_event: TimelineEvent,
    pub event: TimelineEvent,
}

/// Carries Delete Timeline Event Request data across the World store timeline events backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteTimelineEventRequest {
    #[serde(flatten)]
    pub review: PreviewTimelineEventRemovalRequest,
    pub impact_version: String,
}

/// Bind review to both a physical project and the exact event seen in the timeline.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PreviewTimelineEventRemovalRequest {
    #[serde(flatten)]
    pub owner: TimelineEventsRequest,
    pub reviewed_event: TimelineEvent,
}

/// Display affected uses separately from dependencies that require repair first.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TimelineRemovalImpact {
    pub references: Vec<String>,
    pub blockers: Vec<String>,
    pub impact_version: String,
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
