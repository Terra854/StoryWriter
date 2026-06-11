// Defines serialized Rust models for Context pin context entries. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::project_workspace::ProjectWorkspace;
use super::world_entry::WorldEntry;

/// Carries List Pinned Context Entries Request data across the Context pin context entries
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListPinnedContextEntriesRequest {
    pub project_path: String,
}

/// Carries Set Context Entry Pin Request data across the Context pin context entries backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SetContextEntryPinRequest {
    pub project_path: String,
    pub entry_id: String,
    pub pinned: bool,
}

/// Carries Context Entry Candidate data across the Context pin context entries backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextEntryCandidate {
    pub item_type: String,
    pub id: String,
    pub title: String,
    pub content: String,
    pub reason: String,
    pub priority: i32,
    pub source: String,
    pub inclusion: String,
}

/// Carries Pinned Context Entries Response data across the Context pin context entries backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PinnedContextEntriesResponse {
    pub pinned_entries: Vec<WorldEntry>,
    pub context_candidates: Vec<ContextEntryCandidate>,
    pub workspace: ProjectWorkspace,
}

/// Carries Set Context Entry Pin Response data across the Context pin context entries backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SetContextEntryPinResponse {
    pub entry: WorldEntry,
    pub pinned_entries: Vec<WorldEntry>,
    pub context_candidates: Vec<ContextEntryCandidate>,
    pub workspace: ProjectWorkspace,
}
