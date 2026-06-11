// Exercises the External Agent Test Entry Points CLI entrypoint and its durable report output.
use std::path::{Path, PathBuf};

use storytelling_ai_canvas_lib::harness_cli::external_agent::run_external_agent_harness_cli;
use storytelling_ai_canvas_lib::models::stress_runner_external_agent::ExternalAgentHarnessRequest;

/// Returns the repository fixture path shared by backend integration tests.
fn repo_fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .join("tests")
        .join("fixtures")
        .join("stress")
        .join("external-agent-test-entry-points.scenario.json")
}

/// Checks that cli entrypoint writes external agent report.
#[test]
fn cli_entrypoint_writes_external_agent_report() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_external_agent_harness_cli(ExternalAgentHarnessRequest {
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
    assert!(Path::new(&result.report_path).exists());
    assert!(result.workflow_results.iter().any(|workflow| {
        workflow.workflow == "long_form_generation" && workflow.artifact_path.is_some()
    }));
}
