// Exposes Stress runner external agent operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::stress_runner_external_agent::{
    ExternalAgentHarnessRequest, ExternalAgentHarnessResult,
};

/// Handles the run external agent harness Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn run_external_agent_harness(
    request: ExternalAgentHarnessRequest,
) -> Result<ExternalAgentHarnessResult, String> {
    crate::services::stress_runner::external_agent::run_external_agent_harness(request)
}
