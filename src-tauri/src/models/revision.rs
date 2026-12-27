// Defines serialized Rust models for Revision. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Revision data across the Revision backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Revision {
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
    /// Absent on historical notes-only world revisions and manuscript snapshots.
    #[serde(default)]
    pub world_snapshot: Option<WorldRevisionSnapshot>,
    pub revision: Revision,
    pub content: String,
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
