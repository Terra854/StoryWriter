// Exercises the Quality Regression Tracking CLI entrypoint and its durable report output.
use storytelling_ai_canvas_lib::harness_cli::stress_batch::{
    compare_quality_regression_cli, generate_test_project_fixture_cli,
};
use storytelling_ai_canvas_lib::models::stress_runner_batch::{
    GeneratedTestProjectFixtureRequest, QualityRegressionTrackingRequest,
};

/// Includes shared test helpers for Stress Batch.
#[path = "stress_batch_common.rs"]
mod stress_batch_common;

/// Checks that cli entrypoint compares quality regression reports.
#[test]
fn cli_entrypoint_compares_quality_regression_reports() {
    let output = tempfile::tempdir().expect("output dir");
    let baseline = generate_test_project_fixture_cli(GeneratedTestProjectFixtureRequest {
        scenario_path: None,
        scenario: Some(stress_batch_common::scenario("cli-baseline", 0)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://compare-cli".to_string(),
        model_profile: None,
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("baseline");
    let candidate = generate_test_project_fixture_cli(GeneratedTestProjectFixtureRequest {
        scenario_path: None,
        scenario: Some(stress_batch_common::scenario("cli-candidate", 1)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://compare-cli".to_string(),
        model_profile: None,
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("candidate");

    let result = compare_quality_regression_cli(QualityRegressionTrackingRequest {
        baseline_run_report_path: baseline.run_report_path,
        candidate_run_report_path: candidate.run_report_path,
        output_dir: output.path().to_string_lossy().to_string(),
    })
    .expect("compare");

    assert_eq!(result.status,"incompatible");
    assert!(result.continuity_delta > 0);
}
