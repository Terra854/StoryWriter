// Defines serialized Rust models for Document store story metadata. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::project_workspace::ProjectWorkspace;
use crate::models::story::Story;

/// Carries Update Story Metadata Request data across the Document store story metadata backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateStoryMetadataRequest {
    pub project_path: String,
    pub story_id: String,
    pub name: String,
    pub kind: String,
    pub status: String,
    pub logline: String,
    pub timeline_anchor: Option<String>,
}

/// Carries Update Story Metadata Response data across the Document store story metadata
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateStoryMetadataResponse {
    pub story: Story,
    pub workspace: ProjectWorkspace,
}
