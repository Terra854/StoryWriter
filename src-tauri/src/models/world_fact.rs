// Defines serialized Rust models for World fact. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries World Fact data across the World fact backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorldFact {
    pub id: String,
    pub entry_id: String,
    pub predicate: String,
    pub value: String,
    pub source: String,
    pub status: String,
    pub valid_from: Option<i32>,
    pub valid_to: Option<i32>,
    pub confidence: f32,
    /// A named source can optionally point to exact author-selected words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<super::story_memory::EvidenceAnchor>,
    /// Preserve future or legacy record properties on ordinary prose saves.
    #[serde(default, flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}
