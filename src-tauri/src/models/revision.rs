// Defines serialized Rust models for Revision. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Revision data across the Revision backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Revision {
    /// New rows bind the exact snapshot, companion reference, target identity and attribution.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integrity: Option<String>,
    /// Precise milestone time avoids rounding down the autosave interval at a second boundary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at_ms: Option<i64>,
    pub id: String,
    pub target_type: String,
    pub target_id: String,
    pub story_id: Option<String>,
    pub document_id: Option<String>,
    pub entry_id: Option<String>,
    pub title: String,
    pub source: String,
    pub summary: String,
    pub patch_path: Option<String>,
    pub snapshot_path: String,
    pub word_count: usize,
    pub created_at: String,
}

/// Carries List Revisions Request data across the Revision backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListRevisionsRequest {
    pub project_path: String,
    pub target_type: String,
    pub story_id: Option<String>,
    pub document_id: Option<String>,
    pub entry_id: Option<String>,
}

/// Carries List Revisions Response data across the Revision backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListRevisionsResponse {
    /// These project-wide line numbers can be isolated without touching the snapshots.
    #[serde(default)]
    pub damaged_lines: Vec<usize>,
    /// Repair compares the exact file bytes that produced this warning.
    #[serde(default)]
    pub manifest_version: String,
    pub revisions: Vec<Revision>,
}

/// Carries Preview Revision Request data across the Revision backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PreviewRevisionRequest {
    pub project_path: String,
    pub revision_id: String,
}

/// Exact world files complement the existing Markdown snapshot without altering old revisions.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorldRevisionSnapshot {
    pub metadata: String,
    pub raw_facts: Option<String>,
}

/// Carries Preview Revision Response data across the Revision backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PreviewRevisionResponse {
    /// Fingerprints even legacy rows, the original snapshot and optional companion.
    pub preview_token: String,
    /// Absent on historical notes-only world revisions and manuscript snapshots.
    #[serde(default)]
    pub world_snapshot: Option<WorldRevisionSnapshot>,
    pub revision: Revision,
    pub content: String,
}

/// Renderer actions carry the project identity from the workspace that initiated review.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevisionOwner {
    pub project_id: String,
    pub resolved_root: String,
}

/// Carries Restore Revision Request data across the Revision backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RestoreRevisionRequest {
    pub project_path: String,
    pub revision_id: String,
    pub expected_current_content: Option<String>,
}

/// Carries Restore Revision Response data across the Revision backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RestoreRevisionResponse {
    pub revision: Revision,
    pub created_revision: Option<Revision>,
    pub restored_document: Option<crate::models::project_workspace::ProjectDocumentContent>,
    pub restored_world_entry:
        Option<crate::models::world_store_edit_world_entries::WorldEntryDetailsResponse>,
}
