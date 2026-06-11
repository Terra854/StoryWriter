// Defines Rust backend wiring for Stress batch.
use crate::models::stress_runner_batch::{
    BatchStressTestingRequest, BatchStressTestingResult, GeneratedTestProjectFixtureRequest,
    GeneratedTestProjectFixtureResult, LongRunResumeRequest, LongRunResumeResult,
    QualityRegressionTrackingRequest, QualityRegressionTrackingResult,
};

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
