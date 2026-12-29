// Defines serialized Rust models for World fact. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Optional author-reviewed metadata stored under `story_context` on the existing fact record.
/// Empty knowledge lists preserve the historical, viewpoint-neutral interpretation.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct StoryContext {
    #[serde(default)]
    pub known_by: Vec<FactKnowledge>,
    #[serde(default)]
    pub relationships: Vec<FactRelationship>,
    #[serde(default)]
    pub caused_by: Vec<FactCause>,
}

/// A viewpoint gains access at the authored year and optional within-year position.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FactKnowledge {
    pub entry_id: String,
    pub learned_year: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub learned_order: Option<i32>,
}

/// A directed, author-named relationship from the owner of this fact to another entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FactRelationship {
    pub entry_id: String,
    pub label: String,
}

/// Fact IDs are local to their entry, including throughout a chain of causes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct FactCause {
    pub entry_id: String,
    pub fact_id: String,
}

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
    /// Boundary positions are unknown when omitted, including in year-only projects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_from_order: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_to_order: Option<i32>,
    pub confidence: f32,
    /// A named source can optionally point to exact author-selected words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<super::story_memory::EvidenceAnchor>,
    /// Preserve future or legacy record properties on ordinary prose saves.
    #[serde(default, flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}
