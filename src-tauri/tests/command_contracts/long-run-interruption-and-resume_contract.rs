// Locks the Tauri command contract for Long Run Interruption And Resume and protects the
// payload shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::stress_runner_batch::{
    generate_test_project_fixture, resume_long_run,
};
use storytelling_ai_canvas_lib::models::stress_runner_batch::{
    GeneratedTestProjectFixtureRequest, LongRunResumeRequest,
};

/// Includes shared test helpers for Stress Batch.
#[path = "../stress_runner/stress_batch_common.rs"]
mod stress_batch_common;

/// Checks that long run resume command returns checkpoint contract.
#[test]
fn long_run_resume_command_returns_checkpoint_contract() {
    let output = tempfile::tempdir().expect("output dir");
    let fixture = generate_test_project_fixture(GeneratedTestProjectFixtureRequest {
        scenario_path: None,
        scenario: Some(stress_batch_common::scenario("resume-command", 0)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://resume-command".to_string(),
        model_profile: None,
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("fixture");

    let result = resume_long_run(LongRunResumeRequest {
        output_dir: String::new(),
        run_id: None,
        run_report_path: Some(fixture.run_report_path),
    })
    .expect("resume");

    let envelope = serde_json::to_value(&result).expect("json");
    assert_eq!(envelope["status"], "completed");
    assert_eq!(envelope["resumed_from_step"], "compatibility_report");
    assert!(envelope["run"].is_object());
}
