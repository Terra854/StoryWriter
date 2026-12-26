// Defines serialized Rust models for Stress runner batch. These serde types are part of the
// JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::harness_execution::ExecutionMode;
use crate::models::stress_runner_long_form_generation::RunTotals;

use crate::models::stress_runner_long_form_generation::{
    LongFormGenerationResult, LongFormGenerationScenario, LongFormModelProfileInput,
};

/// Carries Generated Test Project Fixture Request data across the Stress runner batch backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GeneratedTestProjectFixtureRequest {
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
    pub max_chapters: Option<usize>,
    #[serde(default)]
    pub max_words: Option<usize>,
}

/// Carries Generated Test Project Fixture Result data across the Stress runner batch backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GeneratedTestProjectFixtureResult {
    /// Legacy reports have no verified mode or accounting schema.
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub mode: Option<ExecutionMode>,
    #[serde(default, flatten)]
    pub totals: RunTotals,
    pub status: String,
    pub scenario_id: String,
    pub project_path: String,
    pub story_count: usize,
    pub document_count: usize,
    pub world_category_count: usize,
    pub world_entry_count: usize,
    pub run_report_path: String,
    pub trace_path: String,
    pub warnings: Vec<String>,
}

/// Carries Batch Stress Limits data across the Stress runner batch backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct BatchStressLimits {
    #[serde(default)]
    pub max_runs: Option<usize>,
    #[serde(default)]
    pub max_words_per_run: Option<usize>,
    #[serde(default)]
    pub max_chapters_per_run: Option<usize>,
}

/// Carries Batch Stress Suite data across the Stress runner batch backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchStressSuite {
    pub suite_id: String,
    #[serde(default)]
    pub scenarios: Vec<LongFormGenerationScenario>,
    #[serde(default)]
    pub scenario_paths: Vec<String>,
    #[serde(default)]
    pub model_profiles: Vec<LongFormModelProfileInput>,
    #[serde(default)]
    pub context_modes: Vec<String>,
    #[serde(default)]
    pub limits: BatchStressLimits,
}

/// Carries Batch Stress Testing Request data across the Stress runner batch backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchStressTestingRequest {
    pub suite: BatchStressSuite,
    #[serde(default)]
    pub output_dir: String,
    #[serde(default)]
    pub model_service_address: String,
}

/// Carries Batch Stress Run Summary data across the Stress runner batch backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchStressRunSummary {
    /// Legacy reports have no verified mode or accounting schema.
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub mode: Option<ExecutionMode>,
    #[serde(default, flatten)]
    pub totals: RunTotals,
    pub run_id: String,
    pub scenario_id: String,
    pub model_profile: String,
    pub context_mode: String,
    #[serde(default)]
    pub route_mode: String,
    #[serde(default)]
    pub route_reason: String,
    pub status: String,
    pub quality_score: f32,
    pub word_count: usize,
    pub structured_response_success_rate: Option<f32>,
    pub continuity_issues_open: usize,
    pub run_report_path: String,
    pub warnings: Vec<String>,
}

/// Carries Batch Stress Testing Result data across the Stress runner batch backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchStressTestingResult {
    /// Legacy reports have no verified mode or accounting schema.
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub mode: Option<ExecutionMode>,
    #[serde(default, flatten)]
    pub totals: RunTotals,
    pub suite_id: String,
    pub status: String,
    pub total_runs: usize,
    pub completed_runs: usize,
    pub aggregate_quality_score: f32,
    pub structured_response_success_rate: Option<f32>,
    pub runs: Vec<BatchStressRunSummary>,
    pub report_path: String,
    pub warnings: Vec<String>,
}

/// Carries Long Run Resume Request data across the Stress runner batch backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LongRunResumeRequest {
    #[serde(default)]
    pub output_dir: String,
    #[serde(default)]
    pub run_id: Option<String>,
    #[serde(default)]
    pub run_report_path: Option<String>,
}

/// Carries Long Run Resume Result data across the Stress runner batch backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LongRunResumeResult {
    pub status: String,
    pub run_id: String,
    pub resumed_from_step: String,
    pub completed_steps: usize,
    pub total_steps: usize,
    pub run_report_path: String,
    #[serde(default)]
    pub run: Option<LongFormGenerationResult>,
    pub warnings: Vec<String>,
}

/// Carries Quality Regression Tracking Request data across the Stress runner batch backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QualityRegressionTrackingRequest {
    pub baseline_run_report_path: String,
    pub candidate_run_report_path: String,
    #[serde(default)]
    pub output_dir: String,
}

/// Carries Quality Regression data across the Stress runner batch backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QualityRegression {
    pub dimension: String,
    pub severity: String,
    pub message: String,
}

/// Carries Quality Regression Tracking Result data across the Stress runner batch backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QualityRegressionTrackingResult {
    /// Only compare two reports with matching, verified provenance.
    #[serde(default)]
    pub mode: Option<ExecutionMode>,
    pub status: String,
    pub baseline_run_id: String,
    pub candidate_run_id: String,
    #[serde(default)]
    pub baseline_route_mode: String,
    #[serde(default)]
    pub candidate_route_mode: String,
    pub quality_score_delta: f32,
    pub continuity_delta: isize,
    pub format_reliability_delta: Option<f32>,
    pub regressions: Vec<QualityRegression>,
    pub summary: String,
    #[serde(default)]
    pub report_path: Option<String>,
    pub warnings: Vec<String>,
}

/// Test-only replay fault. It never changes request fingerprints or controls live execution.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReplayInterruption {
    pub schema_version: u32,
    pub after_committed_targets: usize,
}

/// Immutable per-target receipt. The artifact path is always relative to the fixture project.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CommittedTarget {
    pub task: crate::models::harness_execution::TaskRecord,
    pub document_id: String,
    pub relative_path: String,
    pub intent_digest: String,
    pub digest: String,
    pub word_count: usize,
}

/// Private continuation state, never embedded in the normal project or exported reports.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RunCheckpoint {
    pub schema_version: u32,
    pub run_id: String,
    pub project_path: String,
    pub request: crate::models::stress_runner_long_form_generation::LongFormGenerationRequest,
    pub execution: crate::models::stress_runner_long_form_generation::RunnerExecution,
    pub input_digest: String,
    pub fixture_digest: Option<String>,
    #[serde(default)]
    pub runtime_digest: Option<String>,
    pub total_targets: usize,
    pub completed: Vec<CommittedTarget>,
    pub replay_cursor: usize,
    pub elapsed_ms: u64,
    pub integrity: String,
}

/// Explicit continuation is separate from read-only legacy resume requests.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContinueRun {
    pub report: std::path::PathBuf,
    pub retry_uncertain: Option<String>,
    pub confirm_endpoint: Option<String>,
    pub runtime_manifest: Option<std::path::PathBuf>,
    pub model_file: Option<std::path::PathBuf>,
}
