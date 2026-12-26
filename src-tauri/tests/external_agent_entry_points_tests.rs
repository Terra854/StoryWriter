// Exercises the External Agent Entry Points backend feature through its command contracts and service tests.
/// Includes command-contract tests for External Agent Test Entry Points.
#[path = "command_contracts/external-agent-test-entry-points_contract.rs"]
mod external_agent_test_entry_points_contract;

/// Includes service-level tests for External Agent Test Entry Points.
#[path = "stress_runner/external-agent-test-entry-points_service.rs"]
mod external_agent_test_entry_points_service;

/// Includes CLI entrypoint tests for External Agent Test Entry Points.
#[path = "stress_runner/external-agent-test-entry-points_cli.rs"]
mod external_agent_test_entry_points_cli;

/// The automation wrapper must propagate mode to its child without trusting an address or a trace.
#[test]
fn external_agent_reports_only_observed_child_activity() {
    use storytelling_ai_canvas_lib::models::harness_execution::ExecutionMode;
    use storytelling_ai_canvas_lib::models::stress_runner_external_agent::{
        ExternalAgentHarnessRequest, ExternalAgentScenario,
    };
    use storytelling_ai_canvas_lib::services::stress_runner::external_agent::{
        run_external_agent_harness, run_external_agent_harness_with_execution,
    };
    let fixtures =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/stress");
    let output = tempfile::tempdir().unwrap();
    let mut request = ExternalAgentHarnessRequest {
        scenario: Some(ExternalAgentScenario {
            id: "offline".into(),
            name: "Offline".into(),
            workflows: vec!["long_form_generation".into(), "collect_results".into()],
            long_form_scenario: Some(
                serde_json::from_slice(
                    &std::fs::read(fixtures.join("long-form-generation-harness.scenario.json"))
                        .unwrap(),
                )
                .unwrap(),
            ),
            ..Default::default()
        }),
        model_service_address: "invalid-address".into(),
        output_dir: output.path().to_string_lossy().into_owned(),
        max_chapters: Some(2),
        max_words: Some(360),
        ..Default::default()
    };
    let synthetic = run_external_agent_harness(request.clone()).unwrap();
    assert_eq!(synthetic.mode, Some(ExecutionMode::Synthetic));
    assert_eq!(synthetic.totals.live_calls, 0);
    assert!(synthetic.totals.model_success_rate.is_none());
    assert!(!synthetic.warnings.is_empty());
    let replay = || {
        serde_json::from_value(serde_json::json!({
            "mode":"replay", "schema_version":1,
            "fixture":fixtures.join("replay/two-chapters.jsonl")
        }))
        .unwrap()
    };
    let run = run_external_agent_harness_with_execution(request.clone(), Some(replay())).unwrap();
    assert_eq!(run.mode, Some(ExecutionMode::Replay));
    assert_eq!(run.status, "completed");
    assert!(run.totals.recorded_replies > 0);
    assert_eq!(run.totals.live_calls, 0);
    assert!(run.totals.model_success_rate.is_none());
    // A changed scenario must fail against a frozen replay rather than switching to synthetic.
    request.scenario.as_mut().unwrap().long_form_scenario.as_mut().unwrap().id = "changed".into();
    let failed = run_external_agent_harness_with_execution(request.clone(), Some(replay())).unwrap();
    assert_eq!(failed.status, "partial");
    assert_eq!(failed.workflow_results[0].status, "failed");
    assert!(failed.warnings.iter().any(|message| message == "replay_fingerprint_mismatch"));
    assert_eq!(failed.totals.live_calls, 0);
    let live =
        serde_json::from_value(serde_json::json!({"mode":"live","schema_version":1})).unwrap();
    assert!(run_external_agent_harness_with_execution(request, Some(live)).is_err());
}
