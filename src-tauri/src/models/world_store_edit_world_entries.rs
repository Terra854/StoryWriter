// Defines serialized Rust models for World store edit world entries. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::project_workspace::ProjectWorkspace;
use super::world_entry::WorldEntry;
use super::world_fact::WorldFact;

/// Carries Read World Entry Request data across the World store edit world entries backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReadWorldEntryRequest {
    pub project_path: String,
    pub entry_id: String,
}

/// A single world tab has no dependency on unrelated story or workspace projections.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorldTabSnapshot {
    pub entry: WorldEntry,
    pub notes: String,
    pub disk_version: String,
    pub metadata_version: String,
    pub facts_version: String,
    pub fact_count: usize,
    pub citation_count: usize,
}

/// A prose editor owns only the world entry title and notes. The other files stay native.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveWorldNotesRequest {
    pub project_path: String,
    pub entry_id: String,
    pub name: String,
    pub notes: String,
}

/// A proposal or single author decision bound to the exact reviewed world entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewWorldFactRequest {
    pub project_path: String,
    pub entry_id: String,
    pub expected_disk_version: String,
    pub action: String,
    pub fact_id: Option<String>,
    /// Only an explicit author context action can change these annotations.
    pub story_context: Option<super::world_fact::StoryContext>,
    /// Reviewed disk versions for directly selected causes in other entries.
    #[serde(default)]
    pub cause_versions: std::collections::BTreeMap<String, String>,
    pub predicate: Option<String>,
    pub value: Option<String>,
    pub source: Option<String>,
    pub provenance: Option<super::story_memory::EvidenceAnchor>,
    pub valid_from: Option<i32>,
    pub valid_to: Option<i32>,
    /// Explicit null orders clear a reviewed boundary. Timing actions must send both fields.
    #[serde(default)]
    pub valid_from_order: Option<i32>,
    #[serde(default)]
    pub valid_to_order: Option<i32>,
}

/// Carries World Fact Input data across the World store edit world entries backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorldFactInput {
    pub id: Option<String>,
    pub predicate: String,
    pub value: String,
    pub source: Option<String>,
    pub status: Option<String>,
    pub valid_from: Option<i32>,
    pub valid_to: Option<i32>,
    /// Boundary positions are unknown when omitted, including in year-only projects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_from_order: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_to_order: Option<i32>,
    pub confidence: Option<f32>,
}

/// Carries Extracted World Fact Input data across the World store edit world entries backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExtractedWorldFactInput {
    pub proposal_id: String,
    pub entry_id: String,
    pub predicate: String,
    pub value: String,
    pub source: String,
    pub confidence: f32,
}

/// Carries World Entry Draft Input data across the World store edit world entries backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorldEntryDraftInput {
    pub category_id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub status: String,
    pub summary: String,
    pub notes: String,
    pub facts: Vec<WorldFactInput>,
}

/// Carries Update World Entry Request data across the World store edit world entries backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateWorldEntryRequest {
    pub project_path: String,
    pub entry_id: String,
    pub category_id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub status: String,
    pub summary: String,
    pub notes: String,
    pub facts: Vec<WorldFactInput>,
}

/// Carries World Entry Details Response data across the World store edit world entries backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorldEntryDetailsResponse {
    #[serde(default)]
    pub metadata_version: String,
    #[serde(default)]
    pub facts_version: String,
    #[serde(default)]
    pub disk_version: String,
    /// Research classifications stay aligned with fact positions even for duplicate IDs.
    #[serde(default)]
    pub assessments: Vec<crate::services::world_store::fact_policy::FactAssessment>,
    pub entry: WorldEntry,
    pub notes: String,
    pub facts: Vec<WorldFact>,
    pub workspace: ProjectWorkspace,
}

/// Carries World Entry Edit Proposal data across the World store edit world entries backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorldEntryEditProposal {
    /// Old unversioned proposals may be read or rejected but must be recreated before acceptance.
    #[serde(default)]
    pub expected_disk_version: Option<String>,
    pub id: String,
    pub entry_id: String,
    pub instruction: String,
    pub summary: Option<String>,
    pub notes: Option<String>,
    pub facts: Vec<WorldFactInput>,
    pub status: String,
}

/// Carries World Entry Edit Proposal Request data across the World store edit world entries
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorldEntryEditProposalRequest {
    pub project_path: String,
    pub entry_id: String,
    pub instruction: String,
    pub draft: Option<WorldEntryDraftInput>,
}

/// Carries World Entry Edit Proposal Response data across the World store edit world entries
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorldEntryEditProposalResponse {
    pub proposal: WorldEntryEditProposal,
}

/// Carries Apply World Entry Edit Proposal Request data across the World store edit world
/// entries backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApplyWorldEntryEditProposalRequest {
    pub project_path: String,
    pub proposal: WorldEntryEditProposal,
}

/// Carries Reject World Entry Edit Proposal Request data across the World store edit world
/// entries backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RejectWorldEntryEditProposalRequest {
    pub proposal: WorldEntryEditProposal,
}
