// Exercises the Multi Pass Refinement Runs CLI entrypoint and its durable report output.
use std::path::Path;

use storytelling_ai_canvas_lib::harness_cli::context_refinement::run_multi_pass_refinement_cli;
use storytelling_ai_canvas_lib::models::stress_runner_context_refinement::MultiPassRefinementRequest;

/// Includes shared test helpers for Stress Context Refinement.
#[path = "stress_context_refinement_common.rs"]
mod stress_context_refinement_common;

/// Checks that cli entrypoint runs multi pass refinement.
#[test]
fn cli_entrypoint_runs_multi_pass_refinement() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_multi_pass_refinement_cli(MultiPassRefinementRequest {
        scenario_path: None,
        scenario: Some(stress_context_refinement_common::scenario("refine-cli", 1)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://refine-cli".to_string(),
        model_profile: None,
        max_passes: Some(2),
        min_quality_delta: Some(0.0),
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("multi-pass cli");

    assert!(result.completed_passes >= 2);
    assert!(Path::new(&result.report_path).exists());
}
