// Defines serialized Rust models for World store delete world entries. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::project_workspace::ProjectWorkspace;

/// Carries Delete World Entry Request data across the World store delete world entries backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteWorldEntryRequest {
    pub project_path: String,
    pub entry_id: String,
}

/// Carries Delete World Entry Response data across the World store delete world entries
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteWorldEntryResponse {
    pub workspace: ProjectWorkspace,
}
