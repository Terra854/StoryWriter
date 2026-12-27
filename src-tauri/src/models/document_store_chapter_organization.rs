// Defines serialized Rust models for Document store chapter organization. These serde types
// are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::manuscript_document::ManuscriptDocument;
use crate::models::project_workspace::{ProjectDocumentContent, ProjectWorkspace};

/// Carries Rename Chapter Request data across the Document store chapter organization backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RenameChapterRequest {
    pub project_path: String,
    pub story_id: String,
    pub document_id: String,
    pub title: String,
}

/// Carries Rename Chapter Response data across the Document store chapter organization backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RenameChapterResponse {
    pub document: ManuscriptDocument,
    pub workspace: ProjectWorkspace,
    pub active_document: Option<ProjectDocumentContent>,
}

/// Carries Reorder Chapters Request data across the Document store chapter organization
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReorderChaptersRequest {
    pub project_path: String,
    pub story_id: String,
    pub ordered_document_ids: Vec<String>,
}

/// Carries Reorder Chapters Response data across the Document store chapter organization
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReorderChaptersResponse {
    pub documents: Vec<ManuscriptDocument>,
    pub workspace: ProjectWorkspace,
}

/// Open tabs contribute their saved fingerprint. Closed documents also carry the reviewed tree row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterGuard {
    pub story_id: String,
    pub document_id: String,
    pub disk_version: String,
    pub reviewed: Option<ManuscriptDocument>,
}

/// Tie each new version to exactly the baseline that authorized this structural operation.
#[derive(Debug, Clone, Serialize)]
pub struct ChapterVersion {
    pub story_id: String,
    pub document_id: String,
    pub previous: String,
    pub disk_version: String,
}

/// Keep existing response fields and attach per-owner version acknowledgements for open tabs.
#[derive(Debug, Serialize)]
pub struct CheckedChange<T> {
    #[serde(flatten)]
    pub result: T,
    pub versions: Vec<ChapterVersion>,
}
