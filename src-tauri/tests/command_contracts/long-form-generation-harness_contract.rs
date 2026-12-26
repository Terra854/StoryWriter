// Locks the Tauri command contract for Long Form Generation Harness and protects the payload
// shape consumed by the TypeScript frontend.
use std::path::PathBuf;

use storytelling_ai_canvas_lib::cmd::stress_runner_long_form_generation::run_long_form_generation_harness;
use storytelling_ai_canvas_lib::models::stress_runner_long_form_generation::{
    LongFormGenerationRequest, LongFormModelProfileInput,
};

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

/// Checks that long form generation command returns contract outputs.
#[test]
fn long_form_generation_command_returns_contract_outputs() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_long_form_generation_harness(LongFormGenerationRequest {
        scenario_path: Some(repo_fixture_path().to_string_lossy().to_string()),
        scenario: None,
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://command-contract".to_string(),
        model_profile: Some(LongFormModelProfileInput {
            name: "Contract Model".to_string(),
            model_name: "mock-long-form".to_string(),
            decomposition_enabled: false,
            broad_rewrite_strategy: "full_document_markdown".to_string(),
            context_limit: 0,
        }),
        resume: false,
        max_chapters: Some(2),
        max_words: Some(360),
    })
    .expect("long-form command result");

    assert_eq!(result.status, "completed");
    assert_eq!(result.summary.chapters, 2);
    assert!(result.summary.word_count >= 240);
    // Completed runs are inspectable, never appendable.
    assert!(!result.run_status.can_resume);
    assert_eq!(result.outputs.manuscript_paths.len(), 2);
    assert!(!result.context_choices.is_empty());
    assert!(!result.quality_findings.is_empty());

    let envelope = serde_json::to_value(&result).expect("json contract");
    assert!(envelope["outputs"]["trace_path"].as_str().is_some());
    assert!(envelope["outputs"]["evaluation_path"].as_str().is_some());
    assert!(envelope["outputs"]["compatibility_report_path"].as_str().is_some());
    assert!(envelope["outputs"]["run_report_path"].as_str().is_some());
}
