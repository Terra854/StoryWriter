// Defines serialized Rust models for Entry. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Enumerates the supported Entry Type states for Entry.
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub enum EntryType {
    Character,
    Location,
    Faction,
    Item,
    Lore,
    Other(String),
}

/// Enumerates the supported Canon Status states for Entry.
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub enum CanonStatus {
    Canon,
    Proposed,
    Draft,
    Deprecated,
}

/// Carries Entry data across the Entry backend boundary.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Entry {
    pub id: String,
    pub entry_type: EntryType,
    pub title: String,
    pub canon_status: CanonStatus,
    pub content: String,
    pub file_path: String,
}
