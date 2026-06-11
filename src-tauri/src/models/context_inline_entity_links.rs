// Defines serialized Rust models for Context inline entity links. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::entity_link::EntityLink;
use super::project_workspace::ProjectWorkspace;

/// Carries List Entity Links Request data across the Context inline entity links backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListEntityLinksRequest {
    pub project_path: String,
    pub story_id: String,
    pub document_id: String,
}

/// Carries Create Entity Link Request data across the Context inline entity links backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateEntityLinkRequest {
    pub project_path: String,
    pub story_id: String,
    pub document_id: String,
    pub entry_id: String,
    pub range_start: usize,
    pub range_end: usize,
    #[serde(default)]
    pub text: Option<String>,
}

/// Carries Remove Entity Link Request data across the Context inline entity links backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RemoveEntityLinkRequest {
    pub project_path: String,
    pub story_id: String,
    pub document_id: String,
    pub link_id: String,
}

/// Carries Entity Links Response data across the Context inline entity links backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EntityLinksResponse {
    pub links: Vec<EntityLink>,
    pub workspace: ProjectWorkspace,
}
