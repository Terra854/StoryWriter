// Defines serialized Rust models for Manuscript document. These serde types are part of the
// JSON boundary between TypeScript, project files, and backend services.
use super::entity_link::EntityLink;
use serde::{Deserialize, Serialize};

/// Carries Manuscript Document data across the Manuscript document backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ManuscriptDocument {
    pub id: String,
    pub story_id: String,
    pub title: String,
    pub kind: String,
    pub status: String,
    pub content_path: String,
    pub metadata_path: String,
    pub display_order: i32,
    pub word_count: usize,
    pub scene_count: usize,
    #[serde(default)]
    pub entity_links: Vec<EntityLink>,
    #[serde(default)]
    pub pinned: bool,
    pub created_at: String,
    pub updated_at: String,
    pub last_saved_at: Option<String>,
}
