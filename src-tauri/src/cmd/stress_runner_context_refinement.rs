// Exposes Stress runner context refinement operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::stress_runner_context_refinement::{
    ContextCombinationTestingRequest, ContextCombinationTestingResult, MultiPassRefinementRequest,
    MultiPassRefinementResult,
};

/// Handles the run context combination testing Tauri command by validating inputs and
/// delegating to backend services.
pub fn run_context_combination_testing(
    request: ContextCombinationTestingRequest,
) -> Result<ContextCombinationTestingResult, String> {
    crate::services::stress_runner::context_refinement::run_context_combination_testing(request)
}

/// Handles the run multi pass refinement Tauri command by validating inputs and delegating to
/// backend services.
pub fn run_multi_pass_refinement(
    request: MultiPassRefinementRequest,
) -> Result<MultiPassRefinementResult, String> {
    crate::services::stress_runner::context_refinement::run_multi_pass_refinement(request)
}

/// Keep the original Rust entry points and expose optional execution at the IPC boundary.
pub mod ipc {
    use super::*;
    use crate::models::stress_runner_long_form_generation::RunnerExecution;

    /// Forward a versioned sibling envelope without changing the legacy command name.
    #[tauri::command]
    pub async fn run_context_combination_testing(
        request: ContextCombinationTestingRequest,
        execution: Option<RunnerExecution>,
    ) -> Result<ContextCombinationTestingResult, String> {
        tauri::async_runtime::spawn_blocking(move||crate::services::stress_runner::context_refinement::run_context_combination_testing_with_execution(request,execution)).await.map_err(|_|"runner_unavailable".to_string())?
    }

    /// Forward a versioned sibling envelope without changing the legacy command name.
    #[tauri::command]
    pub async fn run_multi_pass_refinement(
        request: MultiPassRefinementRequest,
        execution: Option<RunnerExecution>,
    ) -> Result<MultiPassRefinementResult, String> {
        tauri::async_runtime::spawn_blocking(move||crate::services::stress_runner::context_refinement::run_multi_pass_refinement_with_execution(
            request, execution,
        )).await.map_err(|_|"runner_unavailable".to_string())?
    }
}
