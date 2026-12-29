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

/// An author choice binds one saved quotation to the editor's exact disk snapshot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BindEntityLinkRequest {
    #[serde(flatten)]
    pub link: CreateEntityLinkRequest,
    pub expected_disk_version: String,
    /// Resolve one previously ambiguous binding even when its chosen occurrence moved.
    #[serde(default)]
    pub replace_link_id: Option<String>,
}

/// The renderer supplies the project identity and canonical path captured when opening.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LinkReviewOwner {
    pub project_id: String,
    pub resolved_root: String,
}

/// The bind acknowledgement needs only the committed owner, never a new project inventory.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LinkOwner {
    pub project_id: String,
    pub root_path: String,
}

/// A link changes metadata only. The editor rebases its version without changing the draft.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BoundEntityLinks {
    pub links: Vec<EntityLink>,
    pub workspace: LinkOwner,
    pub story_id: String,
    pub document_id: String,
    pub disk_version: String,
}
