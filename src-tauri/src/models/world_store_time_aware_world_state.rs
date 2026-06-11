// Defines serialized Rust models for World store time aware world state. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::project_workspace::ProjectWorkspace;
use super::world_entry::WorldEntry;
use super::world_fact::WorldFact;

/// Carries Time Aware World State Request data across the World store time aware world state
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TimeAwareWorldStateRequest {
    pub project_path: String,
    pub entry_id: String,
    pub year: i32,
}

/// Carries Time Aware World State Response data across the World store time aware world state
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TimeAwareWorldStateResponse {
    pub entry: WorldEntry,
    pub year: i32,
    pub active_facts: Vec<WorldFact>,
    pub inactive_facts: Vec<WorldFact>,
    pub context_facts: Vec<WorldFact>,
    pub workspace: ProjectWorkspace,
}
