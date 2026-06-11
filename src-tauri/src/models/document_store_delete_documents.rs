// Defines serialized Rust models for Document store delete documents. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::project_workspace::ProjectWorkspace;

/// Carries Delete Document Request data across the Document store delete documents backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteDocumentRequest {
    pub project_path: String,
    pub story_id: String,
    pub document_id: String,
}

/// Carries Delete Document Response data across the Document store delete documents backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteDocumentResponse {
    pub workspace: ProjectWorkspace,
}
