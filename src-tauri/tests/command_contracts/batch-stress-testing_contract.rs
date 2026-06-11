// Locks the Tauri command contract for Batch Stress Testing and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::stress_runner_batch::run_batch_stress_testing;
use storytelling_ai_canvas_lib::models::stress_runner_batch::{
    BatchStressLimits, BatchStressSuite, BatchStressTestingRequest,
};

/// Includes shared test helpers for Stress Batch.
#[path = "../stress_runner/stress_batch_common.rs"]
mod stress_batch_common;

/// Checks that batch stress testing command returns aggregate contract.
#[test]
fn batch_stress_testing_command_returns_aggregate_contract() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_batch_stress_testing(BatchStressTestingRequest {
        suite: BatchStressSuite {
            suite_id: "batch-command".to_string(),
            scenarios: vec![stress_batch_common::scenario("batch-command-scenario", 0)],
            scenario_paths: Vec::new(),
            model_profiles: Vec::new(),
            context_modes: vec!["auto".to_string(), "pinned".to_string()],
            limits: BatchStressLimits {
                max_runs: Some(2),
                max_words_per_run: Some(240),
                max_chapters_per_run: Some(1),
            },
        },
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://batch-command".to_string(),
    })
    .expect("batch command result");

    let envelope = serde_json::to_value(&result).expect("json");
    assert_eq!(envelope["suite_id"], "batch-command");
    assert_eq!(envelope["total_runs"], 2);
    assert!(envelope["runs"].as_array().is_some_and(|runs| runs.len() == 2));
}
