// Exercises the Generated Test Project Fixtures CLI entrypoint and its durable report output.
use std::path::Path;

use storytelling_ai_canvas_lib::harness_cli::stress_batch::generate_test_project_fixture_cli;
use storytelling_ai_canvas_lib::models::stress_runner_batch::GeneratedTestProjectFixtureRequest;

/// Includes shared test helpers for Stress Batch.
#[path = "stress_batch_common.rs"]
mod stress_batch_common;

/// Checks that cli entrypoint generates fixture project report.
#[test]
fn cli_entrypoint_generates_fixture_project_report() {
    let output = tempfile::tempdir().expect("output dir");
    let result = generate_test_project_fixture_cli(GeneratedTestProjectFixtureRequest {
        scenario_path: None,
        scenario: Some(stress_batch_common::scenario("fixture-cli", 0)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://fixture-cli".to_string(),
        model_profile: None,
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("cli result");

    assert_eq!(result.status, "completed");
    assert!(Path::new(&result.run_report_path).exists());
}
