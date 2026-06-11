// Exposes Stress runner long form generation operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::stress_runner_long_form_generation::{
    LongFormGenerationRequest, LongFormGenerationResult,
};

/// Handles the run long form generation harness Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn run_long_form_generation_harness(
    request: LongFormGenerationRequest,
) -> Result<LongFormGenerationResult, String> {
    crate::services::stress_runner::long_form_generation::run_long_form_generation_harness(request)
}
