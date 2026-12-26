// Exercises Quality Regression Tracking service behavior below the Tauri command layer.
use std::path::Path;

use storytelling_ai_canvas_lib::models::stress_runner_batch::{
    GeneratedTestProjectFixtureRequest, QualityRegressionTrackingRequest,
};
use storytelling_ai_canvas_lib::services::stress_runner::batch::{
    compare_quality_regression, generate_test_project_fixture,
};

/// Includes shared test helpers for Stress Batch.
#[path = "stress_batch_common.rs"]
mod stress_batch_common;

/// Checks that service compares run reports and flags quality regressions.
#[test]
fn service_compares_run_reports_and_flags_quality_regressions() {
    let output = tempfile::tempdir().expect("output dir");
    let baseline = generate_test_project_fixture(GeneratedTestProjectFixtureRequest {
        scenario_path: None,
        scenario: Some(stress_batch_common::scenario("regression-baseline", 0)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://regression".to_string(),
        model_profile: None,
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("baseline result");
    let candidate = generate_test_project_fixture(GeneratedTestProjectFixtureRequest {
        scenario_path: None,
        scenario: Some(stress_batch_common::scenario("regression-candidate", 2)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://regression".to_string(),
        model_profile: None,
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("candidate result");

    let comparison = compare_quality_regression(QualityRegressionTrackingRequest {
        baseline_run_report_path: baseline.run_report_path,
        candidate_run_report_path: candidate.run_report_path,
        output_dir: output.path().to_string_lossy().to_string(),
    })
    .expect("comparison");

    // Different planted contradictions must never declare an improvement or regression.
    assert_eq!(comparison.status, "incompatible");
    assert!(comparison.continuity_delta > 0);
    assert!(comparison.regressions.is_empty());
    assert!(comparison.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}
