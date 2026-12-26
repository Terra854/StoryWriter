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

/// Keep the original Rust entry points and expose optional execution at the IPC boundary.
pub mod ipc {
    use super::*;
    use crate::models::stress_runner_long_form_generation::RunnerExecution;

    /// Forward a versioned sibling envelope without changing the legacy command name.
    #[tauri::command]
    pub async fn run_batch_stress_testing(
        request: BatchStressTestingRequest,
        execution: Option<RunnerExecution>,
    ) -> Result<BatchStressTestingResult, String> {
        tauri::async_runtime::spawn_blocking(move || {
            crate::services::stress_runner::batch::run_batch_stress_testing_with_execution(
                request, execution,
            )
        })
        .await
        .map_err(|_| "runner_unavailable".to_string())?
    }
}

/// Continue explicitly. The existing resume_long_run command remains a read-only inspection.
#[tauri::command]
pub async fn continue_harness_run(
    request: crate::models::stress_runner_batch::ContinueRun,
) -> Result<crate::models::stress_runner_long_form_generation::LongFormGenerationResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::services::stress_runner::long_form_generation::continue_saved(request)
    })
    .await
    .map_err(|_| "runner_unavailable".to_string())?
}

/// Run file operations off the window thread, keeping private mappings in the Rust service.
async fn comparison(
    work: impl FnOnce() -> Result<serde_json::Value, String> + Send + 'static,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|_| "comparison_unavailable")?
}

/// Compare only compatible reports with one declared experimental change.
#[tauri::command]
pub async fn compare_harness_reports(
    baseline: std::path::PathBuf,
    candidate: std::path::PathBuf,
    variable: String,
) -> Result<serde_json::Value, String> {
    comparison(move || {
        crate::services::stress_runner::story_quality::compare_reports(
            &baseline, &candidate, &variable,
        )
    })
    .await
}

/// Issue a reviewer packet without returning its private ordering.
#[tauri::command]
pub async fn create_blind_session(
    baseline: std::path::PathBuf,
    candidate: std::path::PathBuf,
    variable: String,
    output: std::path::PathBuf,
) -> Result<serde_json::Value, String> {
    comparison(move || {
        crate::services::stress_runner::story_quality::blind_create(
            &baseline, &candidate, &variable, &output,
        )
    })
    .await
}

/// Persist one vote using the same exclusive lock as the manual operator.
#[tauri::command]
pub async fn record_blind_vote(
    session: std::path::PathBuf,
    case_id: String,
    reviewer: String,
    choice: String,
) -> Result<serde_json::Value, String> {
    comparison(move || {
        crate::services::stress_runner::story_quality::blind_vote(
            &session, &case_id, &reviewer, &choice,
        )
    })
    .await
}

/// Seal all ballots before exposing aggregate results.
#[tauri::command]
pub async fn close_blind_session(session: std::path::PathBuf) -> Result<serde_json::Value, String> {
    comparison(move || crate::services::stress_runner::story_quality::blind_close(&session)).await
}
