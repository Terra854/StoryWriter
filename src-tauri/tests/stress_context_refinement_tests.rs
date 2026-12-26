// Exercises the Stress Context Refinement backend feature through its command contracts and service tests.
/// Includes CLI entrypoint tests for Context Combination Testing.
#[path = "stress_runner/context-combination-testing_cli.rs"]
mod context_combination_testing_cli;
/// Includes command-contract tests for Context Combination Testing.
#[path = "command_contracts/context-combination-testing_contract.rs"]
mod context_combination_testing_contract;
/// Includes service-level tests for Context Combination Testing.
#[path = "stress_runner/context-combination-testing_service.rs"]
mod context_combination_testing_service;
/// Includes CLI entrypoint tests for Multi Pass Refinement Runs.
#[path = "stress_runner/multi-pass-refinement-runs_cli.rs"]
mod multi_pass_refinement_runs_cli;
/// Includes command-contract tests for Multi Pass Refinement Runs.
#[path = "command_contracts/multi-pass-refinement-runs_contract.rs"]
mod multi_pass_refinement_runs_contract;
/// Includes service-level tests for Multi Pass Refinement Runs.
#[path = "stress_runner/multi-pass-refinement-runs_service.rs"]
mod multi_pass_refinement_runs_service;

/// Drive the documented fault and continuation through the real operator process.
#[test]
fn operator_replay_interruption_is_one_shot_and_inspection_is_read_only() {
    use std::{fs, process::Command};
    let out = tempfile::tempdir().unwrap();
    let invoke = |args: &[&str], code: i32| {
        let output = Command::new(env!("CARGO"))
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .args([
                "run",
                "--locked",
                "--offline",
                "--quiet",
                "-j",
                "1",
                "--example",
                "harness_operator",
                "--",
            ])
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code), "{}", String::from_utf8_lossy(&output.stderr));
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()
    };
    let paused = invoke(
        &[
            "run",
            "--mode",
            "replay",
            "--scenario",
            "../tests/fixtures/stress/long-form-generation-harness.scenario.json",
            "--fixture",
            "../tests/fixtures/stress/replay/three-sections.jsonl",
            "--interrupt-fixture",
            "../tests/fixtures/stress/replay/interrupt-after-first.json",
            "--output",
            out.path().to_str().unwrap(),
        ],
        3,
    );
    assert_eq!(paused["reason"], "replay_interrupted");
    let report = paused["report_path"].as_str().unwrap();
    let before = fs::read(report).unwrap();
    let first = invoke(&["inspect", "--report", report], 0);
    let second = invoke(&["inspect", "--report", report], 0);
    assert_eq!(first, second);
    assert_eq!(first["replay_cursor"], 1);
    assert_eq!(fs::read(report).unwrap(), before);
    let finished = invoke(&["resume", "--report", report], 0);
    assert_eq!(finished["run_id"], paused["run_id"]);
    assert_eq!(finished["completed_tasks"], 3);
    assert_eq!(finished["recorded_replies"], 3);
    assert_eq!(finished["live_calls"], 0);
}

/// Operator comparison regression over withheld synthetic prompts and retrieval policies.
#[path = "stress_runner/held_out_comparisons.rs"]
mod held_out_comparisons;
