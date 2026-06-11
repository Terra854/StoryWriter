// Exposes Stress runner context refinement operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::stress_runner_context_refinement::{
    ContextCombinationTestingRequest, ContextCombinationTestingResult, MultiPassRefinementRequest,
    MultiPassRefinementResult,
};

/// Handles the run context combination testing Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn run_context_combination_testing(
    request: ContextCombinationTestingRequest,
) -> Result<ContextCombinationTestingResult, String> {
    crate::services::stress_runner::context_refinement::run_context_combination_testing(request)
}

/// Handles the run multi pass refinement Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn run_multi_pass_refinement(
    request: MultiPassRefinementRequest,
) -> Result<MultiPassRefinementResult, String> {
    crate::services::stress_runner::context_refinement::run_multi_pass_refinement(request)
}
