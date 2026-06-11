// Exercises the Long Run Interruption And Resume CLI entrypoint and its durable report output.
use storytelling_ai_canvas_lib::harness_cli::stress_batch::{
    generate_test_project_fixture_cli, resume_long_run_cli,
};
use storytelling_ai_canvas_lib::models::stress_runner_batch::{
    GeneratedTestProjectFixtureRequest, LongRunResumeRequest,
};

/// Includes shared test helpers for Stress Batch.
#[path = "stress_batch_common.rs"]
mod stress_batch_common;

/// Checks that cli entrypoint loads resume checkpoint.
#[test]
fn cli_entrypoint_loads_resume_checkpoint() {
    let output = tempfile::tempdir().expect("output dir");
    let fixture = generate_test_project_fixture_cli(GeneratedTestProjectFixtureRequest {
        scenario_path: None,
        scenario: Some(stress_batch_common::scenario("resume-cli", 0)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://resume-cli".to_string(),
        model_profile: None,
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("fixture");

    let resumed = resume_long_run_cli(LongRunResumeRequest {
        output_dir: String::new(),
        run_id: None,
        run_report_path: Some(fixture.run_report_path),
    })
    .expect("resume");

    assert_eq!(resumed.resumed_from_step, "compatibility_report");
}
