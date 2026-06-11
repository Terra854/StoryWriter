// Defines serialized Rust models for Project. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Carries Project data across the Project backend boundary.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Project {
    pub id: Uuid,
    pub path: String,
    pub name: String,
    pub metadata: Value,
}

/// Carries Recent Project data across the Project backend boundary.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct RecentProject {
    pub project_id: String,
    pub name: String,
    pub root_path: String,
    pub last_opened_at: String,
    pub last_active_story_id: Option<String>,
    pub last_active_document_id: Option<String>,
    pub last_workspace_mode: String,
    pub missing: bool,
    pub word_count: u32,
    pub story_count: u32,
    pub active_branch: Option<String>,
}
