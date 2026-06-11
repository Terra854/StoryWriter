// Exercises Batch Stress Testing service behavior below the Tauri command layer.
use std::path::Path;

use storytelling_ai_canvas_lib::models::stress_runner_batch::{
    BatchStressLimits, BatchStressSuite, BatchStressTestingRequest,
};
use storytelling_ai_canvas_lib::models::stress_runner_long_form_generation::LongFormModelProfileInput;
use storytelling_ai_canvas_lib::services::stress_runner::batch::run_batch_stress_testing;

/// Includes shared test helpers for Stress Batch.
#[path = "stress_batch_common.rs"]
mod stress_batch_common;

/// Checks that service runs batch suite across context modes and profiles.
#[test]
fn service_runs_batch_suite_across_context_modes_and_profiles() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_batch_stress_testing(BatchStressTestingRequest {
        suite: BatchStressSuite {
            suite_id: "batch-service".to_string(),
            scenarios: vec![stress_batch_common::scenario("batch-a", 0)],
            scenario_paths: Vec::new(),
            model_profiles: vec![
                LongFormModelProfileInput {
                    name: "Small deterministic".to_string(),
                    model_name: "mock-small".to_string(),
                    decomposition_enabled: false,
                    broad_rewrite_strategy: "full_document_markdown".to_string(),
                    context_limit: 0,
                },
                LongFormModelProfileInput {
                    name: "Large deterministic".to_string(),
                    model_name: "mock-large".to_string(),
                    decomposition_enabled: false,
                    broad_rewrite_strategy: "full_document_markdown".to_string(),
                    context_limit: 0,
                },
            ],
            context_modes: vec!["auto".to_string(), "prioritized".to_string()],
            limits: BatchStressLimits {
                max_runs: Some(3),
                max_words_per_run: Some(240),
                max_chapters_per_run: Some(1),
            },
        },
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://batch".to_string(),
    })
    .expect("batch result");

    assert_eq!(result.status, "completed");
    assert_eq!(result.total_runs, 3);
    assert_eq!(result.completed_runs, 3);
    assert!(result.aggregate_quality_score > 0.0);
    assert!(result.runs.iter().any(|run| run.context_mode == "prioritized"));
    assert!(Path::new(&result.report_path).exists());
}
