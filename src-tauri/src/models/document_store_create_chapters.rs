// Defines serialized Rust models for Document store create chapters. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::manuscript_document::ManuscriptDocument;
use crate::models::project_workspace::{ProjectDocumentContent, ProjectWorkspace};

/// Carries Create Chapter Request data across the Document store create chapters backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateChapterRequest {
    pub project_path: String,
    pub story_id: Option<String>,
    pub title: String,
    pub kind: String,
    pub status: String,
}

/// Carries Create Chapter Response data across the Document store create chapters backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateChapterResponse {
    pub document: ManuscriptDocument,
    pub workspace: ProjectWorkspace,
    pub active_document: ProjectDocumentContent,
}
