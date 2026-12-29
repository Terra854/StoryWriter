// Defines serialized Rust models for Continuity issue. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use super::story_memory::{EvidenceAnchor, SourceDependency};
use serde::{Deserialize, Serialize};

/// Carries Continuity Issue data across the Continuity issue backend boundary.
#[derive(Default, Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContinuityIssue {
    pub id: String,
    pub document_id: String,
    /// The manuscript owner is required for saving a new review decision.
    #[serde(default)]
    pub story_id: Option<String>,
    /// Exact disputed text, when independently present in the manuscript citation.
    #[serde(default)]
    pub current_fact: Option<String>,
    /// Digest of the approved temporal and viewpoint settings, independent of the route.
    #[serde(default)]
    pub interpretation: Option<String>,
    /// Only source quotations verified against this pass enter the review surface.
    #[serde(default)]
    pub evidence: Vec<EvidenceAnchor>,
    /// Recheck every cited source field and its interpretation before author action.
    #[serde(default)]
    pub dependencies: Vec<SourceDependency>,
    /// Older findings without verified evidence default to review-only.
    #[serde(default)]
    pub verification: String,
    /// Declared by the provider or inferred from independent authorized sources.
    /// An absent kind on an old review cannot confer correction or decision authority.
    #[serde(default)]
    pub claim_kind: String,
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
