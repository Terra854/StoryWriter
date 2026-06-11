// Exercises the Long Form Generation Harness CLI entrypoint and its durable report output.
use std::path::PathBuf;

use storytelling_ai_canvas_lib::harness_cli::long_form_generation::run_long_form_generation_harness_cli;
use storytelling_ai_canvas_lib::models::stress_runner_long_form_generation::LongFormGenerationRequest;

/// Returns the repository fixture path shared by backend integration tests.
fn repo_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .join("tests")
        .join("fixtures")
        .join("stress")
        .join("long-form-generation-harness.scenario.json")
}

/// Checks that cli entrypoint writes run report for external harnesses.
#[test]
fn cli_entrypoint_writes_run_report_for_external_harnesses() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_long_form_generation_harness_cli(LongFormGenerationRequest {
        scenario_path: Some(repo_fixture_path().to_string_lossy().to_string()),
        scenario: None,
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://cli".to_string(),
        model_profile: None,
        resume: false,
        max_chapters: Some(1),
        max_words: Some(220),
    })
    .expect("cli result");

    assert_eq!(result.status, "completed");
    assert!(std::path::Path::new(&result.outputs.run_report_path).exists());
    assert!(result.steps.iter().any(|step| step.id == "compatibility_report"));
}
