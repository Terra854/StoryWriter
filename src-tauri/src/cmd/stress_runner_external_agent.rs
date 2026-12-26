// Exposes Stress runner external agent operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::stress_runner_external_agent::{
    ExternalAgentHarnessRequest, ExternalAgentHarnessResult,
};

/// Handles the run external agent harness Tauri command by validating inputs and delegating to
/// backend services.
pub fn run_external_agent_harness(
    request: ExternalAgentHarnessRequest,
) -> Result<ExternalAgentHarnessResult, String> {
    crate::services::stress_runner::external_agent::run_external_agent_harness(request)
}

/// Keep the original Rust entry points and expose optional execution at the IPC boundary.
pub mod ipc {
    use super::*;
    use crate::models::stress_runner_long_form_generation::RunnerExecution;

    /// Forward a versioned sibling envelope without changing the legacy command name.
    #[tauri::command]
    pub async fn run_external_agent_harness(
        request: ExternalAgentHarnessRequest,
        execution: Option<RunnerExecution>,
    ) -> Result<ExternalAgentHarnessResult, String> {
        tauri::async_runtime::spawn_blocking(move||crate::services::stress_runner::external_agent::run_external_agent_harness_with_execution(
            request, execution,
        )).await.map_err(|_|"runner_unavailable".to_string())?
    }
}
