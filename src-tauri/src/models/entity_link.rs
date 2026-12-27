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
    /// Legacy records used byte offsets. New ranges are always in original UTF-16 units.
    #[serde(default)]
    pub anchor: Option<super::story_memory::EvidenceAnchor>,
    /// Only verified links can override a label. Preserve unresolved choices for review.
    #[serde(default)]
    pub status: String,
}
