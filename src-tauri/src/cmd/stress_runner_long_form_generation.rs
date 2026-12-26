// Exposes Stress runner long form generation operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::stress_runner_long_form_generation::{
    LongFormGenerationRequest, LongFormGenerationResult,
};

/// Handles the run long form generation harness Tauri command by validating inputs and
/// delegating to backend services.
pub fn run_long_form_generation_harness(
    request: LongFormGenerationRequest,
) -> Result<LongFormGenerationResult, String> {
    crate::services::stress_runner::long_form_generation::run_long_form_generation_harness(request)
}

/// Keep the original Rust entry points and expose optional execution at the IPC boundary.
pub mod ipc {
    use super::*;
    use crate::models::stress_runner_long_form_generation::RunnerExecution;

    /// Forward a versioned sibling envelope without changing the legacy command name.
    #[tauri::command]
    pub async fn run_long_form_generation_harness(
        request: LongFormGenerationRequest,
        execution: Option<RunnerExecution>,
    ) -> Result<LongFormGenerationResult, String> {
        tauri::async_runtime::spawn_blocking(move || {
            crate::services::stress_runner::long_form_generation::run_with_execution(
                request, execution,
            )
        })
        .await
        .map_err(|_| "runner_unavailable".to_string())?
    }
}
