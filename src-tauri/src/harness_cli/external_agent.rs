// Defines Rust backend wiring for External agent.
use crate::models::stress_runner_external_agent::{
    ExternalAgentHarnessRequest, ExternalAgentHarnessResult,
};

/// Implements the run external agent harness cli operation for External agent.
pub fn run_external_agent_harness_cli(
    request: ExternalAgentHarnessRequest,
) -> Result<ExternalAgentHarnessResult, String> {
    crate::services::stress_runner::external_agent::run_external_agent_harness(request)
}
