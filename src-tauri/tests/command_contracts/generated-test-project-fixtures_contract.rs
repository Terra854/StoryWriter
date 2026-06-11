// Locks the Tauri command contract for Generated Test Project Fixtures and protects the payload
// shape consumed by the TypeScript frontend.
use std::path::Path;

use storytelling_ai_canvas_lib::cmd::stress_runner_batch::generate_test_project_fixture;
use storytelling_ai_canvas_lib::models::stress_runner_batch::GeneratedTestProjectFixtureRequest;

/// Includes shared test helpers for Stress Batch.
#[path = "../stress_runner/stress_batch_common.rs"]
mod stress_batch_common;

/// Checks that generated test project fixture command returns artifact contract.
#[test]
fn generated_test_project_fixture_command_returns_artifact_contract() {
    let output = tempfile::tempdir().expect("output dir");
    let result = generate_test_project_fixture(GeneratedTestProjectFixtureRequest {
        scenario_path: None,
        scenario: Some(stress_batch_common::scenario("fixture-command", 1)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://fixture-command".to_string(),
        model_profile: None,
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("command result");

    let envelope = serde_json::to_value(&result).expect("json");
    assert_eq!(envelope["status"], "completed");
    assert!(envelope["project_path"].as_str().is_some());
    assert!(Path::new(result.run_report_path.as_str()).exists());
}
