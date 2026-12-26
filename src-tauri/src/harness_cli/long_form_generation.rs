// Defines Rust backend wiring for Long form generation.
use crate::models::stress_runner_long_form_generation::{
    LongFormGenerationRequest, LongFormGenerationResult,
};

/// Implements the run long form generation harness cli operation for Long form generation.
pub fn run_long_form_generation_harness_cli(
    request: LongFormGenerationRequest,
) -> Result<LongFormGenerationResult, String> {
    crate::services::stress_runner::long_form_generation::run_long_form_generation_harness(request)
}

/// Pass explicit execution options through unchanged, preserving offline legacy behavior.
pub fn run_with_execution_cli(
    request: LongFormGenerationRequest,
    execution: Option<crate::models::stress_runner_long_form_generation::RunnerExecution>,
) -> Result<LongFormGenerationResult, String> {
    crate::services::stress_runner::long_form_generation::run_with_execution(request, execution)
}
