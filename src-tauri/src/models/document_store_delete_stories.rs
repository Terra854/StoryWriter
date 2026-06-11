// Defines serialized Rust models for Document store delete stories. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::project_workspace::ProjectWorkspace;

/// Carries Delete Story Request data across the Document store delete stories backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteStoryRequest {
    pub project_path: String,
    pub story_id: String,
}

/// Carries Delete Story Response data across the Document store delete stories backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteStoryResponse {
    pub workspace: ProjectWorkspace,
}
