// Defines serialized Rust models for Story. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Carries Story File data across the Story backend boundary.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct StoryFile {
    pub id: String,
    pub title: String,
    pub content: String,
    pub summaries: Value,
    pub file_path: String,
}

/// Carries Story data across the Story backend boundary.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct Story {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub kind: String,
    pub status: String,
    pub logline: String,
    pub timeline_anchor: Option<String>,
    pub display_order: i32,
}
