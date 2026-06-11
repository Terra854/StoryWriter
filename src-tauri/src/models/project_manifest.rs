// Defines serialized Rust models for Project manifest. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Project Manifest data across the Project manifest backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectManifest {
    pub format_version: String,
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    pub active_story_id: Option<String>,
    pub active_document_id: Option<String>,
    pub is_test_artifact: bool,
}
