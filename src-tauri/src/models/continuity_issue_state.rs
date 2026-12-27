// Defines serialized Rust models for Continuity issue state. These serde types are part of the
// JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::continuity_issue::ContinuityIssue;
use super::project_workspace::ProjectWorkspace;
use super::search_result::SearchLoadedDocument;
use super::story_memory::{SourceDependency, SourceKey};

/// Carries Continuity Issue State data across the Continuity issue state backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContinuityIssueState {
    /// Unqualified rows remain readable for review and safe legacy resolution.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<SourceKey>,
    /// Route-independent hash of verified quotations and the disputed detail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision_key: Option<String>,
    /// Store hashes only, never copy an unsaved editor buffer into the state file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<SourceDependency>,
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
    /// Verification requires the original issue, independent of the requested status.
    #[serde(default)]
    pub issue: Option<ContinuityIssue>,
    pub project_path: String,
    #[serde(default)]
    pub story_id: Option<String>,
    /// Include open documents even when the author deleted all their text.
    #[serde(default)]
    pub loaded_documents: Vec<SearchLoadedDocument>,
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
    #[serde(default)]
    pub story_id: Option<String>,
    /// Include open documents even when the author deleted all their text.
    #[serde(default)]
    pub loaded_documents: Vec<SearchLoadedDocument>,
    pub document_id: String,
    pub issue: ContinuityIssue,
    #[serde(default)]
    pub note: Option<String>,
}
