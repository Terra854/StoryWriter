// Locks the Tauri command contract for Multi Pass Refinement Runs and protects the payload
// shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::stress_runner_context_refinement::run_multi_pass_refinement;
use storytelling_ai_canvas_lib::models::stress_runner_context_refinement::MultiPassRefinementRequest;

/// Includes shared test helpers for Stress Context Refinement.
#[path = "../stress_runner/stress_context_refinement_common.rs"]
mod stress_context_refinement_common;

/// Checks that multi pass refinement command returns pass and adjustment contract.
#[test]
fn multi_pass_refinement_command_returns_pass_and_adjustment_contract() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_multi_pass_refinement(MultiPassRefinementRequest {
        scenario_path: None,
        scenario: Some(stress_context_refinement_common::scenario("refine-command", 1)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://refine-command".to_string(),
        model_profile: None,
        max_passes: Some(2),
        min_quality_delta: Some(0.0),
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("multi-pass result");

    let envelope = serde_json::to_value(&result).expect("json");
    assert_eq!(envelope["scenario_id"], "refine-command");
    assert!(envelope["passes"].as_array().is_some_and(|passes| passes.len() >= 2));
    assert!(envelope["adjustments"].as_array().is_some_and(|adjustments| !adjustments.is_empty()));
}
