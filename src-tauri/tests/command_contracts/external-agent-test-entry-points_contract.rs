// Locks the Tauri command contract for External Agent Test Entry Points and protects the
// payload shape consumed by the TypeScript frontend.
use std::fs;
use std::path::{Path, PathBuf};

use storytelling_ai_canvas_lib::cmd::stress_runner_external_agent::run_external_agent_harness;
use storytelling_ai_canvas_lib::models::project_manifest::ProjectManifest;
use storytelling_ai_canvas_lib::models::stress_runner_external_agent::{
    ExternalAgentHarnessRequest, ExternalAgentModelProfileInput,
};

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

/// Checks that external agent command returns project trace report and workflow outputs.
#[test]
fn external_agent_command_returns_project_trace_report_and_workflow_outputs() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_external_agent_harness(ExternalAgentHarnessRequest {
        scenario_path: Some(repo_fixture_path().to_string_lossy().to_string()),
        scenario: None,
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://command-contract".to_string(),
        model_profile: Some(ExternalAgentModelProfileInput {
            name: "Contract Model".to_string(),
            model_name: "mock-agent".to_string(),
        }),
        resume: false,
        max_chapters: Some(2),
        max_words: Some(320),
    })
    .expect("external agent command result");

    assert_eq!(result.status, "completed");
    assert!(Path::new(&result.trace_path).exists());
    assert!(Path::new(&result.report_path).exists());
    assert!(!result.created.category_ids.is_empty());
    assert!(!result.created.entry_ids.is_empty());
    assert!(!result.created.story_ids.is_empty());
    assert!(!result.created.document_ids.is_empty());
    assert!(result
        .workflow_results
        .iter()
        .any(|workflow| workflow.workflow == "long_form_generation"));

    let manifest: ProjectManifest = serde_json::from_str(
        &fs::read_to_string(Path::new(&result.project_path).join("storywriter.project.json"))
            .expect("manifest"),
    )
    .expect("manifest json");
    assert!(manifest.is_test_artifact);

    let envelope = serde_json::to_value(&result).expect("json contract");
    assert!(envelope["created"]["story_ids"].as_array().is_some());
    assert!(envelope["workflow_results"].as_array().is_some());
    assert!(envelope["trace_path"].as_str().is_some());
    assert!(envelope["report_path"].as_str().is_some());
}
