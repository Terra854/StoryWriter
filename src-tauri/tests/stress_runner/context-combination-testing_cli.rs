// Exercises the Context Combination Testing CLI entrypoint and its durable report output.
use std::path::Path;

use storytelling_ai_canvas_lib::harness_cli::context_refinement::run_context_combination_testing_cli;
use storytelling_ai_canvas_lib::models::stress_runner_context_refinement::ContextCombinationTestingRequest;

/// Includes shared test helpers for Stress Context Refinement.
#[path = "stress_context_refinement_common.rs"]
mod stress_context_refinement_common;

/// Checks that cli entrypoint runs context combination testing.
#[test]
fn cli_entrypoint_runs_context_combination_testing() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_context_combination_testing_cli(ContextCombinationTestingRequest {
        scenario_path: None,
        scenario: Some(stress_context_refinement_common::scenario("context-cli", 0)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://context-cli".to_string(),
        model_profile: None,
        combinations: Vec::new(),
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("context combination cli");

    assert_eq!(result.completed_runs, 2);
    assert!(Path::new(&result.report_path).exists());
}
