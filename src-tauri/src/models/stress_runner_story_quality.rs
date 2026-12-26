// Defines serialized Rust models for Stress runner story quality. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::stress_runner_decomposition::{
    StressHarnessAggregationSummary, StressHarnessPhaseArtifact, StressHarnessPhaseTrace,
    StressHarnessResumePoint,
};
use crate::models::stress_runner_long_form_generation::LongFormModelProfileInput;

/// Carries Story Quality Document Input data across the Stress runner story quality backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct StoryQualityDocumentInput {
    pub document_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub content: String,
}

/// Carries Story Quality Evaluation Request data across the Stress runner story quality
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoryQualityEvaluationRequest {
    #[serde(default)]
    pub run_id: String,
    #[serde(default)]
    pub rubric_version: String,
    #[serde(default)]
    pub evaluator_type: String,
    #[serde(default)]
    pub output_dir: String,
    #[serde(default)]
    pub genre: String,
    #[serde(default)]
    pub evaluation_goals: Vec<String>,
    #[serde(default)]
    pub model_profile: Option<LongFormModelProfileInput>,
    #[serde(default)]
    pub documents: Vec<StoryQualityDocumentInput>,
}

/// Carries Story Quality Metric data across the Stress runner story quality backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoryQualityMetric {
    pub document_id: String,
    pub word_count: usize,
    pub paragraph_count: usize,
    pub dialogue_count: usize,
    pub sensory_detail_hits: usize,
    pub concrete_action_hits: usize,
    pub repeated_line_count: usize,
}

/// Unreviewed literary dimensions stay null. Historic numeric assessments remain readable.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StoryQualityScores {
    pub narrative_coherence: Option<f32>,
    pub character_consistency: Option<f32>,
    pub voice: Option<f32>,
    pub pacing: Option<f32>,
    pub scene_craft: Option<f32>,
    pub emotional_believability: Option<f32>,
    pub continuity: Option<f32>,
    pub prose_quality: Option<f32>,
    pub response_format_adherence: f32,
}

/// Carries Story Quality Finding data across the Stress runner story quality backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoryQualityFinding {
    pub id: String,
    pub severity: String,
    pub dimension: String,
    pub document_id: String,
    pub kind: String,
    pub location_hint: String,
    pub message: String,
    pub suggested_improvement: String,
}

/// Carries Story Quality Evaluation Result data across the Stress runner story quality backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StoryQualityEvaluationResult {
    pub run_id: String,
    pub status: String,
    #[serde(default)]
    pub route_mode: String,
    #[serde(default)]
    pub route_reason: String,
    pub rubric_version: String,
    pub evaluator_type: String,
    pub overall_score: f32,
    pub scores: StoryQualityScores,
    pub findings: Vec<StoryQualityFinding>,
    pub metrics: Vec<StoryQualityMetric>,
    pub summary: String,
    #[serde(default)]
    pub report_path: Option<String>,
    #[serde(default)]
    pub phase_trace: Vec<StressHarnessPhaseTrace>,
    #[serde(default)]
    pub phase_artifacts: Vec<StressHarnessPhaseArtifact>,
    #[serde(default)]
    pub aggregation_summary: StressHarnessAggregationSummary,
    #[serde(default)]
    pub safe_resume_point: Option<StressHarnessResumePoint>,
    pub warnings: Vec<String>,
}

/// Intentionally minimal, private review state. The packet is a separate document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ReviewSession {
    pub schema_version: u32,
    pub baseline: std::path::PathBuf,
    pub candidate: std::path::PathBuf,
    pub variable: String,
    pub inputs_digest: String,
    pub packet_digest: String,
    pub assignments: Vec<ReviewAssignment>,
    pub missing_pairs: usize,
    pub votes: Vec<BlindVote>,
    pub closed: bool,
}

/// The random side is fixed once at creation and is absent from the reviewer packet.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ReviewAssignment {
    pub id: String,
    pub source_case: String,
    pub a_is_baseline: bool,
}

/// Only prose and opaque identifiers may enter a reviewer-facing packet.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct MaskedPair {
    pub case_id: String,
    pub a: String,
    pub b: String,
}

/// A reviewer code is local to one review session and uses a short identifier instead of contact details.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BlindVote {
    pub case_id: String,
    pub reviewer: String,
    pub choice: String,
}

/// An issue is supported only when its identity and all frozen source spans agree.
/// Offsets are in UTF-16 units so they can be checked against the review surface.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct EvidenceFinding {
    pub key: String,
    pub spans: Vec<(String, usize, usize)>,
}

/// Evidence expected by the evaluator is never placed in a model prompt.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CaseEvidence {
    pub expected: Vec<EvidenceFinding>,
    pub protected: Vec<String>,
    pub reported: Vec<EvidenceFinding>,
    pub valid_edits: usize,
    pub proposed_edits: usize,
}

/// Keep numerators and denominators with nullable rates for honest aggregation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EvidenceRate {
    pub count: usize,
    pub eligible: usize,
    pub rate: Option<f64>,
}

/// Objective evidence and unsupported claims are independent of blind choices.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EvidenceMetrics {
    pub precision: EvidenceRate,
    pub recall: EvidenceRate,
    pub unsupported: Vec<String>,
    pub valid_edits: EvidenceRate,
    pub preserved: EvidenceRate,
}
