// Defines serialized Rust models for Continuity inline warnings. These serde types are part of
// the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::continuity_issue::{ContinuityIssue, ContinuityIssueRange};

/// Carries Inline Continuity Warnings Request data across the Continuity inline warnings
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InlineContinuityWarningsRequest {
    pub document_id: String,
    pub document_length: usize,
    #[serde(default)]
    pub issues: Vec<ContinuityIssue>,
}

/// Carries Inline Continuity Warning data across the Continuity inline warnings backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InlineContinuityWarning {
    pub id: String,
    pub issue_id: String,
    pub document_id: String,
    pub range: ContinuityIssueRange,
    pub severity: String,
    pub message: String,
    #[serde(default)]
    pub related_entry_ids: Vec<String>,
    #[serde(default)]
    pub related_fact_ids: Vec<String>,
    #[serde(default)]
    pub suggested_action: Option<String>,
}

/// Carries Inline Continuity Warnings Response data across the Continuity inline warnings
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InlineContinuityWarningsResponse {
    pub warnings: Vec<InlineContinuityWarning>,
    pub skipped_issue_ids: Vec<String>,
}
