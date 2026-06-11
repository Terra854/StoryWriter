// Exposes Stress runner harness observability operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::stress_runner_harness_observability::{
    HarnessObservabilityReport, HarnessObservabilityReportRequest,
};
use crate::services::stress_runner::harness_observability;

/// Handles the build harness observability report Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn build_harness_observability_report(
    request: HarnessObservabilityReportRequest,
) -> Result<HarnessObservabilityReport, String> {
    harness_observability::build_harness_observability_report(request)
}
