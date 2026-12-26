// Exercises Context Combination Testing service behavior below the Tauri command layer.
use std::path::Path;

use storytelling_ai_canvas_lib::models::stress_runner_context_refinement::ContextCombinationTestingRequest;
use storytelling_ai_canvas_lib::models::stress_runner_long_form_generation::LongFormContextCombination;
use storytelling_ai_canvas_lib::services::stress_runner::context_refinement::run_context_combination_testing;

/// Includes shared test helpers for Stress Context Refinement.
#[path = "stress_context_refinement_common.rs"]
mod stress_context_refinement_common;

/// Checks that service compares context combinations and writes report.
#[test]
fn service_compares_context_combinations_and_writes_report() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_context_combination_testing(ContextCombinationTestingRequest {
        scenario_path: None,
        scenario: Some(stress_context_refinement_common::scenario("context-service", 0)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://context-service".to_string(),
        model_profile: None,
        combinations: vec![
            LongFormContextCombination { name: "Auto".to_string(), mode: "auto".to_string() },
            LongFormContextCombination { name: "Pinned".to_string(), mode: "pinned".to_string() },
        ],
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("context comparison");

    assert_eq!(result.status, "completed");
    assert_eq!(result.completed_runs, 2);
    assert_eq!(result.total_combinations, 2);
    assert!(result.runs.iter().any(|run| run.context_mode == "pinned"));
    // Identical observations have no preferred retrieval strategy.
    assert!(result.best_run_id.is_empty());
    assert!(result.best_context_mode.is_empty());
    assert!(Path::new(&result.report_path).exists());
}
