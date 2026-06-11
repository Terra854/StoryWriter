// Defines serialized Rust models for World entry. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries World Entry data across the World entry backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorldEntry {
    pub id: String,
    pub project_id: String,
    pub category_id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub status: String,
    pub summary: String,
    pub notes_path: String,
    pub pinned: bool,
}
