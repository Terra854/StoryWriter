// Exposes Stress runner batch operations as Tauri commands. Command functions deserialize
// renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::stress_runner_batch::{
    BatchStressTestingRequest, BatchStressTestingResult, GeneratedTestProjectFixtureRequest,
    GeneratedTestProjectFixtureResult, LongRunResumeRequest, LongRunResumeResult,
    QualityRegressionTrackingRequest, QualityRegressionTrackingResult,
};

/// Handles the generate test project fixture Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn generate_test_project_fixture(
    request: GeneratedTestProjectFixtureRequest,
) -> Result<GeneratedTestProjectFixtureResult, String> {
    crate::services::stress_runner::batch::generate_test_project_fixture(request)
}

/// Handles the run batch stress testing Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn run_batch_stress_testing(
    request: BatchStressTestingRequest,
) -> Result<BatchStressTestingResult, String> {
    crate::services::stress_runner::batch::run_batch_stress_testing(request)
}

/// Handles the resume long run Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn resume_long_run(request: LongRunResumeRequest) -> Result<LongRunResumeResult, String> {
    crate::services::stress_runner::batch::resume_long_run(request)
}

/// Handles the compare quality regression Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn compare_quality_regression(
    request: QualityRegressionTrackingRequest,
) -> Result<QualityRegressionTrackingResult, String> {
    crate::services::stress_runner::batch::compare_quality_regression(request)
}
