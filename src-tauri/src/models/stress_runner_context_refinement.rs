// Defines serialized Rust models for Stress runner context refinement. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::harness_execution::ExecutionMode;
use crate::models::stress_runner_long_form_generation::RunTotals;

use crate::models::stress_runner_long_form_generation::{
    LongFormContextCombination, LongFormGenerationResult, LongFormGenerationScenario,
    LongFormModelProfileInput,
};

/// Carries Context Combination Testing Request data across the Stress runner context
/// refinement backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextCombinationTestingRequest {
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
    pub combinations: Vec<LongFormContextCombination>,
    #[serde(default)]
    pub max_chapters: Option<usize>,
    #[serde(default)]
    pub max_words: Option<usize>,
}

/// Carries Context Combination Run data across the Stress runner context refinement backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContextCombinationRun {
    /// Legacy reports have no verified mode or accounting schema.
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub mode: Option<ExecutionMode>,
    #[serde(default, flatten)]
    pub totals: RunTotals,
    pub combination_name: String,
    pub context_mode: String,
    pub run_id: String,
    #[serde(default)]
    pub route_mode: String,
    #[serde(default)]
    pub route_reason: String,
    pub status: String,
    pub quality_score: f32,
    pub continuity_issues_open: usize,
    pub word_count: usize,
    pub included_context: Vec<String>,
    pub run_report_path: String,
    pub evaluation_path: String,
    pub warnings: Vec<String>,
}

/// Carries Context Combination Testing Result data across the Stress runner context refinement
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContextCombinationTestingResult {
    /// Legacy reports have no verified mode or accounting schema.
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub mode: Option<ExecutionMode>,
    #[serde(default, flatten)]
    pub totals: RunTotals,
    pub scenario_id: String,
    pub status: String,
    pub total_combinations: usize,
    pub completed_runs: usize,
    pub best_context_mode: String,
    pub best_run_id: String,
    pub best_quality_score: f32,
    pub runs: Vec<ContextCombinationRun>,
    pub report_path: String,
    pub warnings: Vec<String>,
}

/// Carries Multi Pass Refinement Request data across the Stress runner context refinement
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MultiPassRefinementRequest {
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
    pub max_passes: Option<usize>,
    #[serde(default)]
    pub min_quality_delta: Option<f32>,
    #[serde(default)]
    pub max_chapters: Option<usize>,
    #[serde(default)]
    pub max_words: Option<usize>,
}

/// Carries Refinement Adjustment data across the Stress runner context refinement backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RefinementAdjustment {
    pub pass_number: usize,
    pub changed_dimension: String,
    pub previous_strategy: String,
    pub new_strategy: String,
    pub reason: String,
}

/// Carries Multi Pass Refinement Pass data across the Stress runner context refinement backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MultiPassRefinementPass {
    /// Legacy reports have no verified mode or accounting schema.
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub mode: Option<ExecutionMode>,
    #[serde(default, flatten)]
    pub totals: RunTotals,
    pub pass_number: usize,
    pub run_id: String,
    pub status: String,
    pub route_label: String,
    #[serde(default)]
    pub route_mode: String,
    #[serde(default)]
    pub route_reason: String,
    pub quality_score: f32,
    pub continuity_issues_open: usize,
    pub run_report_path: String,
    pub adjustments_applied: Vec<RefinementAdjustment>,
}

/// Carries Multi Pass Refinement Result data across the Stress runner context refinement
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MultiPassRefinementResult {
    /// Legacy reports have no verified mode or accounting schema.
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub mode: Option<ExecutionMode>,
    #[serde(default, flatten)]
    pub totals: RunTotals,
    pub scenario_id: String,
    pub status: String,
    pub total_passes: usize,
    pub completed_passes: usize,
    pub baseline_run_id: String,
    pub final_run_id: String,
    pub baseline_quality_score: f32,
    pub final_quality_score: f32,
    pub quality_delta: f32,
    pub passes: Vec<MultiPassRefinementPass>,
    pub adjustments: Vec<RefinementAdjustment>,
    pub report_path: String,
    pub warnings: Vec<String>,
}

/// Carries Scored Long Form Run data across the Stress runner context refinement backend
/// boundary.
#[derive(Debug, Clone)]
pub struct ScoredLongFormRun {
    pub run: LongFormGenerationResult,
    pub route_label: String,
    pub adjusted_quality_score: f32,
    pub adjustments_applied: Vec<RefinementAdjustment>,
}
