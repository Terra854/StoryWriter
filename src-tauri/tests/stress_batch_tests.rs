// Exercises the Stress Batch backend feature through its command contracts and service tests.
/// Includes command-contract tests for Generated Test Project Fixtures.
#[path = "command_contracts/generated-test-project-fixtures_contract.rs"]
mod generated_test_project_fixtures_contract;

/// Includes command-contract tests for Batch Stress Testing.
#[path = "command_contracts/batch-stress-testing_contract.rs"]
mod batch_stress_testing_contract;

/// Includes command-contract tests for Long Run Interruption And Resume.
#[path = "command_contracts/long-run-interruption-and-resume_contract.rs"]
mod long_run_interruption_and_resume_contract;

/// Includes command-contract tests for Quality Regression Tracking.
#[path = "command_contracts/quality-regression-tracking_contract.rs"]
mod quality_regression_tracking_contract;

/// Includes fixture helpers for Generated Test Project Fixtures.
#[path = "stress_runner/generated-test-project-fixtures_service.rs"]
mod generated_test_project_fixtures_service;

/// Includes CLI entrypoint tests for Generated Test Project Fixtures.
#[path = "stress_runner/generated-test-project-fixtures_cli.rs"]
mod generated_test_project_fixtures_cli;

/// Includes service-level tests for Batch Stress Testing.
#[path = "stress_runner/batch-stress-testing_service.rs"]
mod batch_stress_testing_service;

/// Includes CLI entrypoint tests for Batch Stress Testing.
#[path = "stress_runner/batch-stress-testing_cli.rs"]
mod batch_stress_testing_cli;

/// Includes service-level tests for Long Run Interruption And Resume.
#[path = "stress_runner/long-run-interruption-and-resume_service.rs"]
mod long_run_interruption_and_resume_service;

/// Includes CLI entrypoint tests for Long Run Interruption And Resume.
#[path = "stress_runner/long-run-interruption-and-resume_cli.rs"]
mod long_run_interruption_and_resume_cli;

/// Includes service-level tests for Quality Regression Tracking.
#[path = "stress_runner/quality-regression-tracking_service.rs"]
mod quality_regression_tracking_service;

/// Includes CLI entrypoint tests for Quality Regression Tracking.
#[path = "stress_runner/quality-regression-tracking_cli.rs"]
mod quality_regression_tracking_cli;

/// Exercise actual wrapper dispatch, including the legacy request shape with no execution envelope.
#[test]
fn batch_preserves_explicit_replay_and_never_upgrades_an_address_to_live() {
    use storytelling_ai_canvas_lib::models::harness_execution::ExecutionMode;
    use storytelling_ai_canvas_lib::models::stress_runner_batch::{
        BatchStressLimits, BatchStressSuite, BatchStressTestingRequest,
    };
    use storytelling_ai_canvas_lib::services::stress_runner::batch::{
        run_batch_stress_testing, run_batch_stress_testing_with_execution,
    };
    let fixtures =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/stress");
    let output = tempfile::tempdir().unwrap();
    let mut request = BatchStressTestingRequest {
        suite: BatchStressSuite {
            suite_id: "offline".into(),
            scenario_paths: vec![fixtures
                .join("long-form-generation-harness.scenario.json")
                .to_string_lossy()
                .into_owned()],
            scenarios: vec![],
            model_profiles: vec![],
            context_modes: vec![],
            limits: BatchStressLimits::default(),
        },
        output_dir: output.path().to_string_lossy().into_owned(),
        model_service_address: "invalid-address".into(),
    };
    let synthetic = run_batch_stress_testing(request.clone()).unwrap();
    assert_eq!(synthetic.mode, Some(ExecutionMode::Synthetic));
    assert_eq!(synthetic.totals.live_calls, 0);
    assert!(synthetic.structured_response_success_rate.is_none());
    assert!(!synthetic.warnings.is_empty());
    let replay = serde_json::from_value(serde_json::json!({
        "mode":"replay", "schema_version":1,
        "fixture":fixtures.join("replay/three-sections.jsonl")
    }))
    .unwrap();
    let run = run_batch_stress_testing_with_execution(request.clone(), Some(replay)).unwrap();
    assert_eq!(run.mode, Some(ExecutionMode::Replay));
    assert_eq!(run.status, "completed");
    assert_eq!(run.totals.live_calls, 0);
    assert!(run.totals.recorded_replies > 0);
    assert_eq!(run.totals.recorded_replies, run.runs[0].totals.recorded_replies);
    assert!(run.totals.model_success_rate.is_none());
    let live =
        serde_json::from_value(serde_json::json!({"mode":"live","schema_version":1})).unwrap();
    assert!(run_batch_stress_testing_with_execution(request.clone(), Some(live)).is_err());
    request.suite.limits.max_runs = Some(0);
    assert!(run_batch_stress_testing(request).is_err());
}

/// Exercise real disk checkpoints independently of provider calls or private projects.
mod durable_replay {
    use serde_json::json;
    use std::{
        fs,
        path::{Path, PathBuf},
    };
    use storytelling_ai_canvas_lib::{
        harness_cli::stress_batch::{continue_run_cli, inspect_run_report_cli},
        models::stress_runner_long_form_generation::{
            LongFormGenerationRequest, LongFormGenerationResult, RunnerExecution,
        },
        services::stress_runner::long_form_generation::run_with_execution,
    };

    /// Stage disposable scenario and replay copies so input-change cases cannot affect the repository.
    fn run(root: &Path, boundary: Option<usize>) -> LongFormGenerationResult {
        let fixture_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/stress");
        let source = root.join("scenario.json");
        let fixture = root.join("simulated.jsonl");
        fs::copy(fixture_dir.join("long-form-generation-harness.scenario.json"), &source).unwrap();
        fs::copy(fixture_dir.join("replay/three-sections.jsonl"), &fixture).unwrap();
        let control = boundary.map(|count| {
            let path = root.join("pause.json");
            if count == 1 {
                fs::copy(fixture_dir.join("replay/interrupt-after-first.json"), &path).unwrap();
            } else {
                fs::write(
                    &path,
                    json!({"schema_version":1,"after_committed_targets":count}).to_string(),
                )
                .unwrap();
            }
            path
        });
        let request: LongFormGenerationRequest =
            serde_json::from_value(json!({"scenario_path":source,"output_dir":root})).unwrap();
        let execution:RunnerExecution=serde_json::from_value(json!({"schema_version":1,"mode":"replay","fixture":fixture,"interrupt_fixture":control})).unwrap();
        run_with_execution(request, Some(execution)).unwrap()
    }

    /// Resolve known generated files, avoiding dependence on generated project or run names.
    fn bodies(run: &LongFormGenerationResult) -> Vec<Vec<u8>> {
        run.outputs
            .manuscript_paths
            .iter()
            .map(|file| fs::read(Path::new(&run.project_path).join(file)).unwrap())
            .collect()
    }

    /// Inspect twice before continuation, then prove completed output and attempts were never repeated.
    #[test]
    fn continuation_matches_uninterrupted_at_every_interior_boundary() {
        let output = tempfile::tempdir().unwrap();
        let baseline = run(output.path(), None);
        for boundary in 1..=2 {
            let scratch = tempfile::tempdir().unwrap();
            let paused = run(scratch.path(), Some(boundary));
            let report = PathBuf::from(&paused.outputs.run_report_path);
            let bytes = fs::read(&report).unwrap();
            assert_eq!(paused.reason.as_deref(), Some("replay_interrupted"));
            assert!(paused.run_status.can_resume);
            assert_eq!(paused.totals.completed_tasks, boundary);
            let inspect = inspect_run_report_cli(&report).unwrap();
            assert_eq!(inspect["replay_cursor"], boundary);
            assert_eq!(inspect_run_report_cli(&report).unwrap(), inspect);
            assert_eq!(fs::read(&report).unwrap(), bytes);
            let original = bodies(&paused);
            let complete = continue_run_cli(&report, None, None, None, None).unwrap();
            assert_eq!(complete.run_id, paused.run_id);
            assert_eq!(complete.project_path, paused.project_path);
            assert_eq!(complete.status, "completed");
            assert_eq!(complete.totals, baseline.totals);
            assert_eq!(complete.tasks, baseline.tasks);
            assert_eq!(bodies(&complete), bodies(&baseline));
            assert_eq!(&bodies(&complete)[..boundary], &original);
            let finished = fs::read(&report).unwrap();
            assert!(continue_run_cli(&report, None, None, None, None).is_err());
            assert_eq!(fs::read(&report).unwrap(), finished);
        }
    }

    /// Each refusal is side-effect free, so fixing a configuration never destroys previous evidence.
    #[test]
    fn concurrent_writers_corrupt_records_and_mutated_inputs_fail_closed() {
        for fault in
            ["lock", "source", "fixture", "checkpoint", "output", "profile", "intent", "receipt"]
        {
            let scratch = tempfile::tempdir().unwrap();
            let paused = run(scratch.path(), Some(1));
            let root = scratch.path().join("runs").join(&paused.run_id);
            let report = Path::new(&paused.outputs.run_report_path);
            let snapshot = fs::read(report).unwrap();
            let lock =
                fs::OpenOptions::new().read(true).write(true).open(root.join("run.lock")).unwrap();
            match fault {
                "lock" => lock.try_lock().unwrap(),
                "source" => fs::write(scratch.path().join("scenario.json"), "{}").unwrap(),
                "fixture" => fs::write(scratch.path().join("simulated.jsonl"), "{}").unwrap(),
                "checkpoint" => fs::write(root.join("checkpoint.json"), "{").unwrap(),
                "intent" => {
                    fs::write(root.join("intent-draft_chapter_01-1.json"), "\"altered\"").unwrap()
                }
                "receipt" => fs::write(root.join("target-1.json"), "{}").unwrap(),
                "output" => fs::write(
                    Path::new(&paused.project_path).join(&paused.outputs.manuscript_paths[0]),
                    "edited",
                )
                .unwrap(),
                _ => {
                    let path = root.join("checkpoint.json");
                    let mut cp: serde_json::Value =
                        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
                    cp["request"]["model_profile"] = json!({"name":"changed"});
                    fs::write(path, cp.to_string()).unwrap();
                }
            }
            assert!(continue_run_cli(report, None, None, None, None).is_err(), "{fault}");
            assert_eq!(fs::read(report).unwrap(), snapshot);
        }
    }

    /// Simulate a crash after intent and again after an immutable result but before cursor publication.
    #[test]
    fn uncertain_intent_requires_named_retry_and_durable_result_is_reconciled_once() {
        use storytelling_ai_canvas_lib::models::harness_execution::{
            AttemptOutcome, AttemptRecord, TaskRecord,
        };
        use storytelling_ai_canvas_lib::services::stress_runner::step_store::RunStore;
        let output = tempfile::tempdir().unwrap();
        let root = output.path();
        let project = root.join("fixtures/project");
        fs::create_dir_all(project.join("stories/story-main/manuscript")).unwrap();
        let relative = "stories/story-main/manuscript/chapter-1.md";
        fs::write(project.join(relative), "artificial draft").unwrap();
        let synthetic = serde_json::from_str(include_str!(
            "../../tests/fixtures/stress/long-form-generation-harness.scenario.json"
        ))
        .unwrap();
        let request: LongFormGenerationRequest =
            serde_json::from_value(json!({"output_dir":root})).unwrap();
        let manifest = root.join("selected.json");
        fs::write(&manifest, "approved").unwrap();
        let options: RunnerExecution = serde_json::from_value(
            json!({"schema_version":1,"mode":"live","runtime_manifest":manifest}),
        )
        .unwrap();
        let mut store = RunStore::start(
            root,
            "run",
            project.to_str().unwrap(),
            &request,
            &synthetic,
            &options,
            2,
        )
        .unwrap();
        // Exercise the durable binding independently of networking or model installation.
        let runtime =
            json!({"model_alias":"artificial","profile_revision":"one","effective_window":4096});
        store.pin_runtime(&runtime).unwrap();
        let checkpoint = fs::read(root.join("checkpoint.json")).unwrap();
        store.intend("draft_chapter_01-1", "fingerprint").unwrap();
        drop(store);
        let mut store = RunStore::open(root, "run").unwrap();
        store.verify_runtime(&runtime).unwrap();
        let mut changed_profile = runtime.clone();
        changed_profile["profile_revision"] = json!("two");
        assert!(store.verify_runtime(&changed_profile).is_err());
        fs::write(&manifest, "changed").unwrap();
        assert!(store.verify_runtime(&runtime).is_err());
        fs::write(&manifest, "approved").unwrap();
        store.reconcile().unwrap();
        assert_eq!(store.uncertain().as_deref(), Some("draft_chapter_01-1"));
        assert!(store.check_retry(None).is_err());
        assert!(store.check_retry(Some("draft_chapter_01-2")).is_err());
        assert_eq!(store.check_retry(Some("draft_chapter_01-1")).unwrap(), 1);
        let task = TaskRecord {
            task_id: "draft_chapter_01".into(),
            phase: "draft_chapters".into(),
            section_id: Some("chapter-1".into()),
            attempts: vec![AttemptRecord {
                ordinal: 1,
                elapsed_ms: 7,
                trigger: "initial".into(),
                outcome: AttemptOutcome::Complete,
                usage: Default::default(),
            }],
            validated: true,
        };
        // A crash leaves an intent, not proof that the original request reached dispatch.
        let mut retried = task.clone();
        retried.attempts[0].trigger = "retry_uncertain".into();
        retried.attempts[0].ordinal = 2;
        retried.attempts.insert(
            0,
            AttemptRecord {
                ordinal: 1,
                elapsed_ms: 0,
                trigger: "uncertain".into(),
                outcome: AttemptOutcome::Unknown,
                usage: Default::default(),
            },
        );
        let totals = storytelling_ai_canvas_lib::services::stress_runner::accounting::account(
            storytelling_ai_canvas_lib::models::harness_execution::ExecutionMode::Live,
            1,
            &[retried],
        );
        assert_eq!((totals.live_calls, totals.retries), (1, 1));
        assert_eq!(totals.live_structured.unwrap().recovered, 1);
        store.commit(&task, "chapter-1", relative, 2).unwrap();
        drop(store);
        fs::write(root.join("checkpoint.json"), checkpoint).unwrap();
        let mut recovered = RunStore::open(root, "run").unwrap();
        recovered.reconcile().unwrap();
        recovered.reconcile().unwrap();
        assert_eq!(recovered.uncertain(), None);
        assert_eq!(recovered.state.completed.len(), 1);
        assert_eq!(recovered.state.replay_cursor, 1);
        assert_eq!(recovered.state.elapsed_ms, 7);
    }
}
