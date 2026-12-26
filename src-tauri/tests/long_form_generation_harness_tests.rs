// Exercises the Long Form Generation Harness backend feature through its command contracts and service tests.
/// Includes command-contract tests for Long Form Generation Harness.
#[path = "command_contracts/long-form-generation-harness_contract.rs"]
mod long_form_generation_harness_contract;

/// Includes service-level tests for Long Form Generation Harness.
#[path = "stress_runner/long-form-generation-harness_service.rs"]
mod long_form_generation_harness_service;

/// Includes CLI entrypoint tests for Long Form Generation Harness.
#[path = "stress_runner/long-form-generation-harness_cli.rs"]
mod long_form_generation_harness_cli;

/// Includes performance guard tests for Stress.
#[path = "stress_runner/stress_perf.rs"]
mod stress_perf;

/// Protects mode disclosure and logical denominators at the public runner boundary.
mod diagnostic_execution {
    use serde_json::json;
    use std::{fs, path::Path};
    use storytelling_ai_canvas_lib::models::{
        harness_execution::{AttemptOutcome, AttemptRecord, ExecutionMode, TaskRecord},
        stress_runner_long_form_generation::{LongFormGenerationRequest, RunnerExecution},
    };
    use storytelling_ai_canvas_lib::services::stress_runner::{
        accounting::account,
        long_form_generation::{run_long_form_generation_harness, run_with_execution},
    };

    /// The invalid-address probe must stay completely offline for legacy requests.
    fn request(output: &Path) -> LongFormGenerationRequest {
        serde_json::from_value(json!({
            "scenario_path": concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/fixtures/stress/long-form-generation-harness.scenario.json"),
            "output_dir": output, "model_service_address": "invalid-address?token=never-log-this",
            "max_chapters":2, "max_words":360
        })).unwrap()
    }

    /// A populated address is never evidence that a model ran.
    #[test]
    fn legacy_address_has_no_live_rate_or_secret_in_trace() {
        let out = tempfile::tempdir().unwrap();
        let result = run_long_form_generation_harness(request(out.path())).unwrap();
        let report = serde_json::to_value(&result).unwrap();
        assert_eq!(report["mode"], "synthetic");
        assert_eq!(report["schema_version"], 1);
        assert_eq!(report["live_calls"], 0);
        assert_eq!(report["recorded_replies"], 0);
        assert_eq!(report["completed_tasks"], 2);
        assert!(report["summary"]["structured_response_success_rate"].is_null());
        assert!(!result.warnings.is_empty());
        assert!(!result.run_status.can_resume);
        let recent_dir = out.path().join("recent");
        let recent=storytelling_ai_canvas_lib::services::project_store::recent_projects::remember_project_from_root(
            recent_dir, &result.project_path).unwrap();
        assert!(recent.is_empty());
        for path in [
            &result.outputs.trace_path,
            &result.outputs.compatibility_report_path,
            &result.outputs.run_report_path,
        ] {
            assert!(!fs::read_to_string(path).unwrap().contains("never-log-this"));
        }
    }

    /// Refuse unknown protocol, ambiguous scenario and unauthorized live requests before allocation.
    #[test]
    fn invalid_requests_cannot_emit_success_or_substitute_synthetic() {
        let out = tempfile::tempdir().unwrap();
        for options in [
            json!({"schema_version":2,"mode":"synthetic"}),
            json!({"schema_version":1,"mode":"live","confirm_endpoint":"invalid-address"}),
            json!({"schema_version":1,"mode":"replay"}),
        ] {
            let options: RunnerExecution = serde_json::from_value(options).unwrap();
            assert!(run_with_execution(request(out.path()), Some(options)).is_err());
        }
        assert!(serde_json::from_value::<RunnerExecution>(
            json!({"schema_version":1,"mode":"other"})
        )
        .is_err());
        let mut ambiguous = request(out.path());
        ambiguous.scenario = Some(
            serde_json::from_str(include_str!(
                "../../tests/fixtures/stress/long-form-generation-harness.scenario.json"
            ))
            .unwrap(),
        );
        assert!(run_long_form_generation_harness(ambiguous).is_err());
        assert_eq!(fs::read_dir(out.path()).unwrap().count(), 0);
    }

    /// Repairs and retries can overlap, but strict and recovered successes cannot.
    #[test]
    fn four_structured_tasks_use_logical_denominators() {
        let records = [("one", 1, true), ("two", 1, true), ("three", 2, true), ("four", 1, false)]
            .map(|(id, count, validated)| TaskRecord {
                task_id: id.into(),
                phase: "draft_chapters".into(),
                section_id: None,
                validated,
                attempts: (1..=count)
                    .map(|ordinal| AttemptRecord {
                        ordinal,
                        trigger: if ordinal > 1 { "repair" } else { "initial" }.into(),
                        elapsed_ms: 3,
                        usage: Default::default(),
                        outcome: if ordinal == count && validated {
                            AttemptOutcome::Complete
                        } else {
                            AttemptOutcome::Failed
                        },
                    })
                    .collect(),
            });
        let totals = account(ExecutionMode::Replay, 4, &records);
        let rates = totals.replay_structured.unwrap();
        assert_eq!(
            (rates.first_pass_rate, rates.recovered_rate, rates.final_rate),
            (Some(0.5), Some(0.25), Some(0.75))
        );
        assert_eq!(
            (totals.live_calls, totals.recorded_replies, totals.retries, totals.repair_requests),
            (0, 5, 1, 1)
        );
        assert_eq!((totals.completed_tasks, totals.failed_tasks, totals.elapsed_ms), (3, 1, 15));
        assert_eq!(totals.model_success_rate, None);
        let zero = account(ExecutionMode::Live, 1, &[]);
        assert_eq!((zero.skipped_tasks, zero.model_success_rate), (1, None));
    }

    /// Run Cargo's actual example so exit-code propagation and stream separation are covered.
    #[test]
    fn operator_process_inspects_without_reexecution_and_sanitizes_errors() {
        use std::process::Command;
        let out = tempfile::tempdir().unwrap();
        let result = run_long_form_generation_harness(request(out.path())).unwrap();
        let report = &result.outputs.run_report_path;
        let before = fs::read(report).unwrap();
        let invoke = |args: &[&str]| {
            Command::new(env!("CARGO"))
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
                .unwrap()
        };
        let inspected = invoke(&["inspect", "--report", report]);
        assert_eq!(
            inspected.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&inspected.stderr)
        );
        let json: serde_json::Value = serde_json::from_slice(&inspected.stdout).unwrap();
        assert_eq!(json["run_id"], result.run_id);
        assert_eq!(fs::read(report).unwrap(), before);
        let mut changed: serde_json::Value = serde_json::from_slice(&before).unwrap();
        changed["run_id"] = json!("../not-a-run");
        changed["reason"] = json!("never-log-this");
        let tampered = out.path().join("tampered.json");
        fs::write(&tampered, changed.to_string()).unwrap();
        let invalid = invoke(&["inspect", "--report", tampered.to_str().unwrap()]);
        assert_eq!(invalid.status.code(), Some(2));
        assert!(!String::from_utf8_lossy(&invalid.stdout).contains("never-log-this"));
        // Oversized directory names fail after the run has been allocated.
        let mut scenario: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/stress/long-form-generation-harness.scenario.json"
        ))
        .unwrap();
        scenario["name"] = json!("z".repeat(500));
        let path = out.path().join("long-name.json");
        fs::write(&path, scenario.to_string()).unwrap();
        let failed = invoke(&[
            "run",
            "--mode",
            "synthetic",
            "--scenario",
            path.to_str().unwrap(),
            "--output",
            out.path().to_str().unwrap(),
        ]);
        assert_eq!(failed.status.code(), Some(3));
        let summary: serde_json::Value = serde_json::from_slice(&failed.stdout).unwrap();
        assert!(uuid::Uuid::parse_str(summary["run_id"].as_str().unwrap()).is_ok());
        assert_eq!(summary["reason"], "run_failed");
        let rejected = invoke(&["run", "--mode", "live", "--api-key", "never-log-this"]);
        assert_eq!(rejected.status.code(), Some(2));
        assert!(!String::from_utf8_lossy(&rejected.stderr).contains("never-log-this"));
    }
}
