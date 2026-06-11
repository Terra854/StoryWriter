// Exercises the Batch Stress Testing CLI entrypoint and its durable report output.
use std::path::Path;

use storytelling_ai_canvas_lib::harness_cli::stress_batch::run_batch_stress_testing_cli;
use storytelling_ai_canvas_lib::models::stress_runner_batch::{
    BatchStressLimits, BatchStressSuite, BatchStressTestingRequest,
};

/// Includes shared test helpers for Stress Batch.
#[path = "stress_batch_common.rs"]
mod stress_batch_common;

/// Checks that cli entrypoint writes batch report.
#[test]
fn cli_entrypoint_writes_batch_report() {
    let output = tempfile::tempdir().expect("output dir");
    let result = run_batch_stress_testing_cli(BatchStressTestingRequest {
        suite: BatchStressSuite {
            suite_id: "batch-cli".to_string(),
            scenarios: vec![stress_batch_common::scenario("batch-cli-scenario", 0)],
            scenario_paths: Vec::new(),
            model_profiles: Vec::new(),
            context_modes: vec!["auto".to_string()],
            limits: BatchStressLimits {
                max_runs: Some(1),
                max_words_per_run: Some(240),
                max_chapters_per_run: Some(1),
            },
        },
        output_dir: output.path().to_string_lossy().to_string(),
        model_service_address: "mock://batch-cli".to_string(),
    })
    .expect("cli result");

    assert_eq!(result.completed_runs, 1);
    assert!(Path::new(&result.report_path).exists());
}
