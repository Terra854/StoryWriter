// Defines serialized Rust models for Context entity peek cards. These serde types are part of
// the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::project_workspace::ProjectWorkspace;

/// Carries Read Entity Peek Card Request data across the Context entity peek cards backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReadEntityPeekCardRequest {
    pub project_path: String,
    pub entry_id: String,
    #[serde(default)]
    pub view_year: Option<i32>,
}

/// Carries Entity Peek Fact data across the Context entity peek cards backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EntityPeekFact {
    pub id: String,
    pub predicate: String,
    pub value: String,
    pub source: String,
    pub status: String,
    pub active: bool,
    pub valid_from: Option<i32>,
    pub valid_to: Option<i32>,
}

/// Carries Entity Peek Card data across the Context entity peek cards backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EntityPeekCard {
    pub entry_id: String,
    pub name: String,
    pub category_id: String,
    pub category_name: String,
    pub category_icon: String,
    pub category_accent: String,
    pub status: String,
    pub summary: String,
    pub pinned: bool,
    pub current_state: String,
    pub facts: Vec<EntityPeekFact>,
    pub notes_excerpt: String,
}

/// Carries Entity Peek Card Response data across the Context entity peek cards backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EntityPeekCardResponse {
    pub card: EntityPeekCard,
    pub workspace: ProjectWorkspace,
}
