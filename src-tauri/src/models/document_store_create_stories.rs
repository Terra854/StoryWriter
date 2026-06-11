// Defines serialized Rust models for Document store create stories. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::project_workspace::{ProjectDocumentContent, ProjectWorkspace};
use crate::models::story::Story;

/// Carries Create Story Request data across the Document store create stories backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateStoryRequest {
    pub project_path: String,
    pub name: String,
    pub kind: String,
    pub status: String,
    pub timeline_anchor: Option<String>,
    pub logline: String,
}

/// Carries Create Story Response data across the Document store create stories backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateStoryResponse {
    pub story: Story,
    pub workspace: ProjectWorkspace,
    pub active_document: ProjectDocumentContent,
}
