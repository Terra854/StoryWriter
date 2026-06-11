// Defines serialized Rust models for Entity link. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Entity Link data across the Entity link backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EntityLink {
    pub id: String,
    pub document_id: String,
    pub entry_id: String,
    pub range_start: usize,
    pub range_end: usize,
    pub text: String,
}
