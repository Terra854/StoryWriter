// Exercises Generated Test Project Fixtures service behavior below the Tauri command layer.
use std::fs;
use std::path::Path;

use storytelling_ai_canvas_lib::models::project_manifest::ProjectManifest;
use storytelling_ai_canvas_lib::models::stress_runner_batch::GeneratedTestProjectFixtureRequest;
use storytelling_ai_canvas_lib::services::stress_runner::batch::generate_test_project_fixture;

/// Includes shared test helpers for Stress Batch.
#[path = "stress_batch_common.rs"]
mod stress_batch_common;

/// Checks that service generates repeatable test project fixture artifacts.
#[test]
fn service_generates_repeatable_test_project_fixture_artifacts() {
    let output = tempfile::tempdir().expect("output dir");
    let result = generate_test_project_fixture(GeneratedTestProjectFixtureRequest {
        scenario_path: None,
        scenario: Some(stress_batch_common::scenario("fixture-service", 1)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://fixture".to_string(),
        model_profile: None,
        max_chapters: Some(2),
        max_words: Some(360),
    })
    .expect("fixture result");

    assert_eq!(result.status, "completed");
    assert_eq!(result.story_count, 1);
    assert_eq!(result.document_count, 2);
    assert!(result.world_category_count >= 2);
    assert!(Path::new(&result.run_report_path).exists());
    assert!(Path::new(&result.trace_path).exists());

    let manifest: ProjectManifest = serde_json::from_str(
        &fs::read_to_string(Path::new(&result.project_path).join("storywriter.project.json"))
            .expect("manifest"),
    )
    .expect("manifest json");
    assert!(manifest.is_test_artifact);
}
