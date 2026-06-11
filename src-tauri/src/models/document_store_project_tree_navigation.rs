// Defines serialized Rust models for Document store project tree navigation. These serde types
// are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Project Tree Navigation Request data across the Document store project tree
/// navigation backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectTreeNavigationRequest {
    pub project_path: String,
}

/// Carries Project Tree Document Node data across the Document store project tree navigation
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectTreeDocumentNode {
    pub id: String,
    pub story_id: String,
    pub document_id: String,
    pub title: String,
    pub kind: String,
    pub status: String,
    pub word_count: usize,
    pub scene_count: usize,
    pub active: bool,
}

/// Carries Project Tree Story Node data across the Document store project tree navigation
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectTreeStoryNode {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub status: String,
    pub active: bool,
    pub document_count: usize,
    pub documents: Vec<ProjectTreeDocumentNode>,
}

/// Carries Project Tree Navigation Response data across the Document store project tree
/// navigation backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectTreeNavigationResponse {
    pub stories: Vec<ProjectTreeStoryNode>,
    pub document_count: usize,
    pub world_entry_count: usize,
}
