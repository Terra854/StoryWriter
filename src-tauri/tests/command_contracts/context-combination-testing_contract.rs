// Locks the Tauri command contract for Context Combination Testing and protects the payload
// shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::stress_runner_context_refinement::run_context_combination_testing;
use storytelling_ai_canvas_lib::models::stress_runner_context_refinement::ContextCombinationTestingRequest;
use storytelling_ai_canvas_lib::models::stress_runner_long_form_generation::LongFormContextCombination;

/// Includes shared test helpers for Stress Context Refinement.
#[path = "../stress_runner/stress_context_refinement_common.rs"]
mod stress_context_refinement_common;

/// Checks that context combination testing command returns comparison contract.
#[test]
fn context_combination_testing_command_returns_comparison_contract() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_context_combination_testing(ContextCombinationTestingRequest {
        scenario_path: None,
        scenario: Some(stress_context_refinement_common::scenario("context-command", 0)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://context-command".to_string(),
        model_profile: None,
        combinations: vec![
            LongFormContextCombination { name: "Auto".to_string(), mode: "auto".to_string() },
            LongFormContextCombination { name: "Wide".to_string(), mode: "wide".to_string() },
        ],
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("context combination result");

    let envelope = serde_json::to_value(&result).expect("json");
    assert_eq!(envelope["scenario_id"], "context-command");
    assert_eq!(envelope["total_combinations"], 2);
    assert!(envelope["best_context_mode"].is_string());
    assert!(envelope["runs"].as_array().is_some_and(|runs| runs.len() == 2));
}
