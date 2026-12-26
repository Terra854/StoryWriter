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
    assert_eq!(result.final_quality_score, result.baseline_quality_score);
    let first = &result.passes[0];
    let baseline: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&first.run_report_path).unwrap()).unwrap();
    let trace =
        std::fs::read_to_string(baseline["outputs"]["trace_path"].as_str().unwrap()).unwrap();
    assert!(!trace.contains("A repeatable scenario tests context routing."));
    let draft = trace
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .find(|row| row["step"] == "draft_chapters" && row["prompt"]["revision"].is_string())
        .unwrap();
    assert_eq!(draft["prompt"]["revision"], baseline["prompt_revision"]);
    assert!(draft["prompt"]["composed_digest"].is_string());
    assert!(draft["prompt"]["references"].is_array());
    for pass in &result.passes {
        assert_eq!(pass.quality_score, first.quality_score);
        assert_eq!(pass.continuity_issues_open, first.continuity_issues_open);
        let current: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&pass.run_report_path).unwrap()).unwrap();
        for key in [
            "scenario_revision",
            "source_revision",
            "prompt_revision",
            "evidence_revision",
            "scoring_revision",
            "settings_revision",
        ] {
            assert_eq!(current[key], baseline[key], "{key}");
        }
    }
    assert!(result
        .adjustments
        .iter()
        .all(|adjustment| adjustment.changed_dimension == "retrieval_policy"));
    assert!(Path::new(&result.report_path).exists());
}
