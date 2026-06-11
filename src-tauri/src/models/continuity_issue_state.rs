// Defines serialized Rust models for Continuity issue state. These serde types are part of the
// JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::continuity_issue::ContinuityIssue;
use super::project_workspace::ProjectWorkspace;

/// Carries Continuity Issue State data across the Continuity issue state backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContinuityIssueState {
    pub document_id: String,
    pub issue_id: String,
    pub status: String,
    #[serde(default)]
    pub note: Option<String>,
    pub updated_at: String,
}

/// Carries Update Continuity Issue State Request data across the Continuity issue state
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateContinuityIssueStateRequest {
    pub project_path: String,
    pub document_id: String,
    pub issue_id: String,
    pub status: String,
    #[serde(default)]
    pub note: Option<String>,
}

/// Carries Continuity Issue State Response data across the Continuity issue state backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContinuityIssueStateResponse {
    pub state: ContinuityIssueState,
    pub states: Vec<ContinuityIssueState>,
    pub workspace: ProjectWorkspace,
}

/// Carries Planned Revision From Continuity Issue Request data across the Continuity issue
/// state backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PlannedRevisionFromContinuityIssueRequest {
    pub project_path: String,
    pub document_id: String,
    pub issue: ContinuityIssue,
    #[serde(default)]
    pub note: Option<String>,
}
