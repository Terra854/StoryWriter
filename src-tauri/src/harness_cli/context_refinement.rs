// Defines Rust backend wiring for Context refinement.
use crate::models::stress_runner_context_refinement::{
    ContextCombinationTestingRequest, ContextCombinationTestingResult, MultiPassRefinementRequest,
    MultiPassRefinementResult,
};

/// Implements the run context combination testing cli operation for Context refinement.
pub fn run_context_combination_testing_cli(
    request: ContextCombinationTestingRequest,
) -> Result<ContextCombinationTestingResult, String> {
    crate::services::stress_runner::context_refinement::run_context_combination_testing(request)
}

/// Implements the run multi pass refinement cli operation for Context refinement.
pub fn run_multi_pass_refinement_cli(
    request: MultiPassRefinementRequest,
) -> Result<MultiPassRefinementResult, String> {
    crate::services::stress_runner::context_refinement::run_multi_pass_refinement(request)
}
