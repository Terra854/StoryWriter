// Defines serialized Rust models for World store create world entries. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::project_workspace::ProjectWorkspace;
use super::world_entry::WorldEntry;

/// Carries Create World Entry Request data across the World store create world entries backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateWorldEntryRequest {
    pub project_path: String,
    pub category_id: String,
    pub name: String,
    pub status: String,
    pub summary: String,
}

/// Carries World Entry Response data across the World store create world entries backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorldEntryResponse {
    pub entry: WorldEntry,
    pub workspace: ProjectWorkspace,
}
