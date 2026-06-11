// Exercises Multi Pass Refinement Runs service behavior below the Tauri command layer.
use std::path::Path;

use storytelling_ai_canvas_lib::models::stress_runner_context_refinement::MultiPassRefinementRequest;
use storytelling_ai_canvas_lib::services::stress_runner::context_refinement::run_multi_pass_refinement;

/// Includes shared test helpers for Stress Context Refinement.
#[path = "stress_context_refinement_common.rs"]
mod stress_context_refinement_common;

/// Checks that service runs baseline and refined pass with adjustments.
#[test]
fn service_runs_baseline_and_refined_pass_with_adjustments() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_multi_pass_refinement(MultiPassRefinementRequest {
        scenario_path: None,
        scenario: Some(stress_context_refinement_common::scenario("refine-service", 1)),
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://refine-service".to_string(),
        model_profile: None,
        max_passes: Some(3),
        min_quality_delta: Some(0.1),
        max_chapters: Some(1),
        max_words: Some(240),
    })
    .expect("multi-pass refinement");

    assert_eq!(result.status, "completed");
    assert!(result.completed_passes >= 2);
    assert_ne!(result.baseline_run_id, result.final_run_id);
    assert!(result.final_quality_score >= result.baseline_quality_score);
    assert!(result
        .adjustments
        .iter()
        .any(|adjustment| adjustment.changed_dimension == "prose_quality"));
    assert!(Path::new(&result.report_path).exists());
}
