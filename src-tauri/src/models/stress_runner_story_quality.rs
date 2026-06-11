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

/// Carries Story Quality Scores data across the Stress runner story quality backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StoryQualityScores {
    pub narrative_coherence: f32,
    pub character_consistency: f32,
    pub voice: f32,
    pub pacing: f32,
    pub scene_craft: f32,
    pub emotional_believability: f32,
    pub continuity: f32,
    pub prose_quality: f32,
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

/// Calculates aggregate story-quality scores for harness reports.
impl StoryQualityScores {
    /// Averages all rubric dimensions into one comparable quality score.
    pub fn average(&self) -> f32 {
        let total = self.narrative_coherence
            + self.character_consistency
            + self.voice
            + self.pacing
            + self.scene_craft
            + self.emotional_believability
            + self.continuity
            + self.prose_quality
            + self.response_format_adherence;
        (total / 9.0 * 10.0).round() / 10.0
    }
}
