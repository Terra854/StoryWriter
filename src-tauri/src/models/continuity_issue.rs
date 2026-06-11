// Defines serialized Rust models for Continuity issue. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Continuity Issue data across the Continuity issue backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContinuityIssue {
    pub id: String,
    pub document_id: String,
    #[serde(default)]
    pub range: Option<ContinuityIssueRange>,
    pub severity: String,
    pub message: String,
    #[serde(default)]
    pub related_entry_ids: Vec<String>,
    #[serde(default)]
    pub related_fact_ids: Vec<String>,
    #[serde(default)]
    pub suggested_action: Option<String>,
    #[serde(default)]
    pub suggested_edit: Option<ContinuityIssueSuggestedEdit>,
    pub status: String,
}

/// Carries Continuity Issue Range data across the Continuity issue backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContinuityIssueRange {
    pub start: usize,
    pub end: usize,
}

/// Carries Continuity Issue Suggested Edit data across the Continuity issue backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContinuityIssueSuggestedEdit {
    pub original_text: String,
    pub replacement_text: String,
    #[serde(default)]
    pub range: Option<ContinuityIssueRange>,
    #[serde(default)]
    pub review_mode: Option<String>,
}
