// Defines Rust backend wiring for Stress batch.
use crate::models::stress_runner_batch::{
    BatchStressTestingRequest, BatchStressTestingResult, GeneratedTestProjectFixtureRequest,
    GeneratedTestProjectFixtureResult, LongRunResumeRequest, LongRunResumeResult,
    QualityRegressionTrackingRequest, QualityRegressionTrackingResult,
};

/// Read one typed report without following artifact references or contacting a service.
/// Older reports cannot establish actual calls, so their rates stay unavailable.
pub fn inspect_run_report_cli(report: &std::path::Path) -> Result<serde_json::Value, String> {
    use serde_json::json;
    let record = crate::services::stress_runner::batch::read_run_report(
        report.to_str().ok_or("invalid_report_path")?,
    )?;
    let current = record.schema_version == 1 && record.mode.is_some();
    let mut summary = if current {
        serde_json::to_value(&record.totals).map_err(|_| "invalid_report")?
    } else {
        json!({"model_success_rate":null,"live_calls":null})
    };
    if record.mode == Some(crate::models::harness_execution::ExecutionMode::Replay) {
        summary["replay_cursor"] = json!(record.totals.recorded_replies);
    }
    summary["run_id"] = json!(record.run_id);
    summary["mode"] = if current { json!(record.mode) } else { json!("unverified") };
    summary["status"] = json!(record.status);
    // Report files may be supplied by an external operator. Only expose recognized reason codes.
    summary["reason"] = json!(record.reason.filter(|reason| matches!(
        reason.as_str(),
        "replay_interrupted"
            | "replay_exhausted"
            | "replay_unused_replies"
            | "replay_order_mismatch"
            | "replay_fingerprint_mismatch"
            | "cancelled"
            | "interrupted"
            | "truncated"
            | "refused"
            | "invalid_structure"
            | "deadline_exceeded"
            | "attempt_limit"
            | "invalid_frame"
            | "missing_terminal"
            | "response_too_large"
            | "runtime_mismatch"
            | "budget_exceeded"
            | "unsupported_format"
            | "unknown_completion"
            | "uncertain_send"
    )));
    Ok(summary)
}

/// Implements the generate test project fixture cli operation for Stress batch.
pub fn generate_test_project_fixture_cli(
    request: GeneratedTestProjectFixtureRequest,
) -> Result<GeneratedTestProjectFixtureResult, String> {
    crate::services::stress_runner::batch::generate_test_project_fixture(request)
}

/// Implements the run batch stress testing cli operation for Stress batch.
pub fn run_batch_stress_testing_cli(
    request: BatchStressTestingRequest,
) -> Result<BatchStressTestingResult, String> {
    crate::services::stress_runner::batch::run_batch_stress_testing(request)
}

/// Implements the resume long run cli operation for Stress batch.
pub fn resume_long_run_cli(request: LongRunResumeRequest) -> Result<LongRunResumeResult, String> {
    crate::services::stress_runner::batch::resume_long_run(request)
}

/// Implements the compare quality regression cli operation for Stress batch.
pub fn compare_quality_regression_cli(
    request: QualityRegressionTrackingRequest,
) -> Result<QualityRegressionTrackingResult, String> {
    crate::services::stress_runner::batch::compare_quality_regression(request)
}

/// Continue only a verified run, requiring a fresh destination and local model for live work.
pub fn continue_run_cli(
    report: &std::path::Path,
    retry_uncertain: Option<&str>,
    confirm_endpoint: Option<&str>,
    runtime_manifest: Option<&std::path::Path>,
    model_file: Option<&std::path::Path>,
) -> Result<crate::models::stress_runner_long_form_generation::LongFormGenerationResult, String> {
    use crate::models::stress_runner_batch::ContinueRun;
    crate::services::stress_runner::long_form_generation::continue_saved(ContinueRun {
        report: report.to_path_buf(),
        retry_uncertain: retry_uncertain.map(str::to_owned),
        confirm_endpoint: confirm_endpoint.map(str::to_owned),
        runtime_manifest: runtime_manifest.map(std::path::Path::to_path_buf),
        model_file: model_file.map(std::path::Path::to_path_buf),
    })
}
