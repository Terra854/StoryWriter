// Exercises Long Run Interruption And Resume service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::stress_runner_batch::{
    GeneratedTestProjectFixtureRequest, LongRunResumeRequest,
};
use storytelling_ai_canvas_lib::services::stress_runner::batch::{
    generate_test_project_fixture, resume_long_run,
};

/// Includes shared test helpers for Stress Batch.
#[path = "stress_batch_common.rs"]
mod stress_batch_common;

/// Checks that service resumes from durable run report boundary.
#[test]
fn service_resumes_from_durable_run_report_boundary() {
    let output = tempfile::tempdir().expect("output dir");
    let fixture = generate_test_project_fixture(GeneratedTestProjectFixtureRequest {
        scenario_path: None,
        scenario: Some(stress_batch_common::scenario("resume-service", 0)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://resume".to_string(),
        model_profile: None,
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("fixture result");

    let resumed = resume_long_run(LongRunResumeRequest {
        output_dir: String::new(),
        run_id: None,
        run_report_path: Some(fixture.run_report_path),
    })
    .expect("resume result");

    assert_eq!(resumed.status, "completed");
    assert_eq!(resumed.completed_steps, resumed.total_steps);
    assert_eq!(resumed.resumed_from_step, "compatibility_report");
    assert!(resumed.run.is_some());
    assert!(resumed.warnings.iter().any(|warning| warning.contains("already completed")));
}
