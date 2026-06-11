// Defines Rust backend wiring for Harness observability.
use crate::models::stress_runner_harness_observability::{
    HarnessObservabilityReport, HarnessObservabilityReportRequest,
};
use crate::services::stress_runner::harness_observability;

/// Implements the build harness observability report cli operation for Harness observability.
pub fn build_harness_observability_report_cli(
    request: HarnessObservabilityReportRequest,
) -> Result<HarnessObservabilityReport, String> {
    harness_observability::build_harness_observability_report(request)
}
