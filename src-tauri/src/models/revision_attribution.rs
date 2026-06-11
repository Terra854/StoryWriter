// Defines serialized Rust models for Revision attribution. These serde types are part of the
// JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::revision::Revision;

/// Carries Revision Attribution Request data across the Revision attribution backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RevisionAttributionRequest {
    pub project_path: String,
    pub target_type: String,
    #[serde(default)]
    pub story_id: Option<String>,
    #[serde(default)]
    pub document_id: Option<String>,
    #[serde(default)]
    pub entry_id: Option<String>,
}

/// Carries Revision Source Count data across the Revision attribution backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RevisionSourceCount {
    pub source: String,
    pub label: String,
    pub count: usize,
}

/// Carries Revision Attribution Response data across the Revision attribution backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RevisionAttributionResponse {
    pub revisions: Vec<Revision>,
    pub counts: Vec<RevisionSourceCount>,
    pub manual_count: usize,
    pub ai_assisted_count: usize,
    pub restored_count: usize,
    pub imported_count: usize,
    pub system_count: usize,
    pub latest_source: Option<String>,
    pub trust_summary: String,
}
