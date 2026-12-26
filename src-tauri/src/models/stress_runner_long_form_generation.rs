// Defines serialized Rust models for Stress runner long form generation. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use crate::models::harness_execution::{ExecutionMode, TaskRecord, TokenUsage};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Explicit opt-in envelope, separate from legacy request literals and persisted evidence.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RunnerExecution {
    pub schema_version: u32,
    pub mode: ExecutionMode,
    #[serde(default)]
    pub fixture: Option<String>,
    #[serde(default)]
    pub interrupt_fixture: Option<String>,
    #[serde(default)]
    pub scenario_revision: String,
    #[serde(default)]
    pub scoring_revision: String,
    #[serde(default)]
    pub profile: Option<String>,
    #[serde(default)]
    pub confirm_endpoint: Option<String>,
    #[serde(default)]
    pub runtime_manifest: Option<String>,
    #[serde(default)]
    pub model_file: Option<String>,
}

/// Each attempted structured task contributes to exactly one outcome bin.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct StructuredRates {
    pub attempted_tasks: usize,
    pub strict: usize,
    pub recovered: usize,
    pub failed: usize,
    pub first_pass_rate: Option<f32>,
    pub recovered_rate: Option<f32>,
    pub final_rate: Option<f32>,
}

/// Aggregate counts stay separate from per-mode rates and nullable measured usage.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct RunTotals {
    pub requested_tasks: usize,
    pub completed_tasks: usize,
    pub failed_tasks: usize,
    pub cancelled_tasks: usize,
    pub skipped_tasks: usize,
    pub live_calls: usize,
    pub recorded_replies: usize,
    pub retries: usize,
    pub repair_requests: usize,
    pub preflight_contacts: usize,
    pub counting_contacts: usize,
    pub elapsed_ms: u64,
    pub usage: TokenUsage,
    pub model_success_rate: Option<f32>,
    pub replay_structured: Option<StructuredRates>,
    pub live_structured: Option<StructuredRates>,
}

use crate::models::stress_runner_decomposition::{
    StressHarnessAggregationSummary, StressHarnessPhaseArtifact, StressHarnessPhaseTrace,
    StressHarnessResumePoint,
};

/// Carries Long Form Scenario Fixture data across the Stress runner long form generation
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct LongFormScenarioFixture {
    #[serde(default = "default_fixture_mode")]
    pub mode: String,
    #[serde(default)]
    pub seed: String,
    #[serde(default)]
    pub required_categories: Vec<String>,
    #[serde(default)]
    pub intentional_contradictions: usize,
}

/// Carries Long Form Context Combination data across the Stress runner long form generation
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LongFormContextCombination {
    pub name: String,
    pub mode: String,
}

/// Carries Long Form Story Plan data across the Stress runner long form generation backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LongFormStoryPlan {
    pub title: String,
    #[serde(default)]
    pub premise: String,
    #[serde(default)]
    pub chapter_titles: Vec<String>,
}

/// Carries Long Form Generation Scenario data across the Stress runner long form generation
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LongFormGenerationScenario {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub genre: String,
    pub target_length_words: usize,
    #[serde(default = "default_story_count")]
    pub story_count: usize,
    #[serde(default)]
    pub worldbuilding_density: String,
    #[serde(default)]
    pub timeline_complexity: String,
    #[serde(default)]
    pub fixture: LongFormScenarioFixture,
    #[serde(default)]
    pub workflows: Vec<String>,
    #[serde(default)]
    pub context_combinations: Vec<LongFormContextCombination>,
    #[serde(default)]
    pub evaluation_goals: Vec<String>,
    #[serde(default)]
    pub story_plan: Option<LongFormStoryPlan>,
}

/// Carries Long Form Model Profile Input data across the Stress runner long form generation
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct LongFormModelProfileInput {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub model_name: String,
    #[serde(default)]
    pub decomposition_enabled: bool,
    #[serde(default = "default_broad_rewrite_strategy")]
    pub broad_rewrite_strategy: String,
    #[serde(default)]
    pub context_limit: usize,
}

/// Carries Long Form Generation Request data across the Stress runner long form generation
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LongFormGenerationRequest {
    #[serde(default)]
    pub scenario_path: Option<String>,
    #[serde(default)]
    pub scenario: Option<LongFormGenerationScenario>,
    #[serde(default)]
    pub output_dir: String,
    #[serde(default)]
    pub model_service_address: String,
    #[serde(default)]
    pub model_profile: Option<LongFormModelProfileInput>,
    #[serde(default)]
    pub resume: bool,
    #[serde(default)]
    pub max_chapters: Option<usize>,
    #[serde(default)]
    pub max_words: Option<usize>,
}

/// Carries Long Form Run Status data across the Stress runner long form generation backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LongFormRunStatus {
    pub run_id: String,
    pub status: String,
    pub current_step: String,
    pub completed_steps: usize,
    pub total_steps: usize,
    #[serde(default)]
    pub current_document_id: Option<String>,
    pub word_count_generated: usize,
    #[serde(default)]
    pub last_trace_id: Option<String>,
    pub can_resume: bool,
}

/// Carries Long Form Run Outputs data across the Stress runner long form generation backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LongFormRunOutputs {
    pub manuscript_paths: Vec<String>,
    pub trace_path: String,
    pub evaluation_path: String,
    pub compatibility_report_path: String,
    pub run_report_path: String,
}

/// Carries Long Form Run Summary data across the Stress runner long form generation backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LongFormRunSummary {
    pub word_count: usize,
    pub chapters: usize,
    pub structured_response_success_rate: Option<f32>,
    pub quality_score: f32,
    pub continuity_issues_open: usize,
}

/// Carries Long Form Context Choice data across the Stress runner long form generation backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LongFormContextChoice {
    pub step_id: String,
    pub document_id: String,
    pub context_mode: String,
    pub included: Vec<String>,
    pub reason: String,
}

/// Carries Long Form Quality Finding data across the Stress runner long form generation
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LongFormQualityFinding {
    pub id: String,
    pub severity: String,
    pub category: String,
    pub message: String,
    pub document_id: String,
}

/// Carries Long Form Run Step data across the Stress runner long form generation backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LongFormRunStep {
    pub id: String,
    pub label: String,
    pub status: String,
    #[serde(default)]
    pub artifact_path: Option<String>,
}

/// Carries Long Form Generation Result data across the Stress runner long form generation
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LongFormGenerationResult {
    /// Sanitized service evidence. No profile secrets or operator-selected paths.
    #[serde(default)]
    pub runtime: serde_json::Value,
    // A missing mode means the report predates evidence-based accounting.
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub mode: Option<ExecutionMode>,
    #[serde(default, flatten)]
    pub totals: RunTotals,
    #[serde(default)]
    pub tasks: Vec<TaskRecord>,
    #[serde(default)]
    pub synthetic_inputs: bool,
    #[serde(default)]
    pub scenario_revision: String,
    #[serde(default)]
    pub source_revision: String,
    #[serde(default)]
    pub evidence_revision: String,
    #[serde(default)]
    pub scoring_revision: String,
    #[serde(default)]
    pub prompt_revision: String,
    #[serde(default)]
    pub retrieval_policy: String,
    #[serde(default)]
    pub model_identity: String,
    #[serde(default)]
    pub settings_revision: String,
    #[serde(default)]
    pub case_outputs: BTreeMap<String, String>,
    #[serde(default)]
    pub reason: Option<String>,
    pub run_id: String,
    pub status: String,
    #[serde(default)]
    pub route_mode: String,
    #[serde(default)]
    pub route_reason: String,
    pub project_path: String,
    pub outputs: LongFormRunOutputs,
    pub summary: LongFormRunSummary,
    pub run_status: LongFormRunStatus,
    pub steps: Vec<LongFormRunStep>,
    #[serde(default)]
    pub phase_trace: Vec<StressHarnessPhaseTrace>,
    #[serde(default)]
    pub phase_artifacts: Vec<StressHarnessPhaseArtifact>,
    #[serde(default)]
    pub aggregation_summary: StressHarnessAggregationSummary,
    #[serde(default)]
    pub safe_resume_point: Option<StressHarnessResumePoint>,
    pub context_choices: Vec<LongFormContextChoice>,
    pub quality_findings: Vec<LongFormQualityFinding>,
    pub warnings: Vec<String>,
}

/// Implements the default fixture mode operation for Stress runner long form generation.
fn default_fixture_mode() -> String {
    "generate".to_string()
}

/// Implements the default story count operation for Stress runner long form generation.
fn default_story_count() -> usize {
    1
}

/// Implements the default broad rewrite strategy operation for Stress runner long form
/// generation.
fn default_broad_rewrite_strategy() -> String {
    "full_document_markdown".to_string()
}
