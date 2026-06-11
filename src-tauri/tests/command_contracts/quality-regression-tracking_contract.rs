// Locks the Tauri command contract for Quality Regression Tracking and protects the payload
// shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::stress_runner_batch::{
    compare_quality_regression, generate_test_project_fixture,
};
use storytelling_ai_canvas_lib::models::stress_runner_batch::{
    GeneratedTestProjectFixtureRequest, QualityRegressionTrackingRequest,
};

/// Includes shared test helpers for Stress Batch.
#[path = "../stress_runner/stress_batch_common.rs"]
mod stress_batch_common;

/// Checks that quality regression tracking command returns compare contract.
#[test]
fn quality_regression_tracking_command_returns_compare_contract() {
    let output = tempfile::tempdir().expect("output dir");
    let baseline = generate_test_project_fixture(GeneratedTestProjectFixtureRequest {
        scenario_path: None,
        scenario: Some(stress_batch_common::scenario("compare-baseline", 0)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://compare".to_string(),
        model_profile: None,
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("baseline");
    let candidate = generate_test_project_fixture(GeneratedTestProjectFixtureRequest {
        scenario_path: None,
        scenario: Some(stress_batch_common::scenario("compare-candidate", 1)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://compare".to_string(),
        model_profile: None,
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("candidate");

    let result = compare_quality_regression(QualityRegressionTrackingRequest {
        baseline_run_report_path: baseline.run_report_path,
        candidate_run_report_path: candidate.run_report_path,
        output_dir: output.path().to_string_lossy().to_string(),
    })
    .expect("compare");

    let envelope = serde_json::to_value(&result).expect("json");
    assert!(envelope["quality_score_delta"].as_f64().is_some());
    assert!(envelope["continuity_delta"].as_i64().is_some());
    assert!(envelope["regressions"].as_array().is_some());
}
