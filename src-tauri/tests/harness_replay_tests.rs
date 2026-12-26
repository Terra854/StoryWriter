// Exercises ordered offline provider events, including malformed and incomplete output.
use serde_json::{json, Value};
use std::{fs, path::Path};
use storytelling_ai_canvas_lib::{
    models::stress_runner_long_form_generation::{LongFormGenerationRequest, RunnerExecution},
    services::{
        ai_harness::execution::{AttemptProvider, AttemptRequest},
        stress_runner::{long_form_generation::run_with_execution, replay::ReplayCursor},
    },
};

/// Tests never read user projects, captures, runtime configuration or an actual endpoint.
fn fixture(name: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/stress/replay").join(name),
    )
    .unwrap()
}

/// The next expected task must be chosen by the caller before decoding its response.
#[test]
fn rejects_order_digest_exhaustion_and_surplus_independently() {
    let data = fixture("two-chapters.jsonl");
    let mut cursor = ReplayCursor::parse(&data).unwrap();
    let first: Value = serde_json::from_str(data.lines().next().unwrap()).unwrap();
    let mut selected = AttemptRequest {
        task_id: "unplanned".into(),
        phase: "draft_chapters".into(),
        section_id: Some("chapter-1".into()),
        attempt_index: 1,
        expected_request_digest: first["expected_request_digest"].as_str().unwrap().into(),
    };
    assert_eq!(cursor.provide(&selected).unwrap_err(), "replay_order_mismatch");
    selected.task_id = "draft_chapter_01".into();
    let digest = std::mem::take(&mut selected.expected_request_digest);
    assert_eq!(cursor.provide(&selected).unwrap_err(), "replay_fingerprint_mismatch");
    selected.expected_request_digest = digest;
    cursor.provide(&selected).unwrap();
    assert_eq!(cursor.finish().unwrap_err(), "replay_unused_replies");
    let mut single = ReplayCursor::parse(data.lines().next().unwrap()).unwrap();
    single.provide(&selected).unwrap();
    assert_eq!(single.provide(&selected).unwrap_err(), "replay_exhausted");
    single.finish().unwrap();
    assert!(ReplayCursor::parse("").is_err());
}

/// Vary only the artificial event stream and caps under the same source scenario.
fn run(stream: &str, two: bool) -> Value {
    let output = tempfile::tempdir().unwrap();
    let file = output.path().join("fixture.jsonl");
    fs::write(&file, stream).unwrap();
    let mut input = json!({
        "scenario_path":concat!(env!("CARGO_MANIFEST_DIR"),"/../tests/fixtures/stress/long-form-generation-harness.scenario.json"),
        "output_dir":output.path()
    });
    if two {
        input["max_chapters"] = json!(2);
        input["max_words"] = json!(360);
    }
    let request: LongFormGenerationRequest = serde_json::from_value(input).unwrap();
    let execution: RunnerExecution =
        serde_json::from_value(json!({"schema_version":1,"mode":"replay","fixture":file})).unwrap();
    let run = run_with_execution(request, Some(execution)).unwrap();
    for path in &run.outputs.manuscript_paths {
        let content = fs::read_to_string(Path::new(&run.project_path).join(path)).unwrap();
        assert!(content.contains("Harbor"));
        assert!(!content.contains("Scene beat"));
    }
    serde_json::to_value(run).unwrap()
}

/// Only complete, validated fixture replies can materialize prose.
#[test]
fn direct_and_section_runs_consume_exactly_their_own_replies() {
    for (name, count) in [("two-chapters.jsonl", 2), ("three-sections.jsonl", 3)] {
        let result = run(&fixture(name), count == 2);
        assert_eq!(result["status"], "completed");
        assert_eq!(result["completed_tasks"], count);
        assert_eq!(result["mode"], "replay");
        assert_eq!(result["recorded_replies"], count);
        assert_eq!(result["live_calls"], 0);
        assert_eq!(result["replay_structured"]["final_rate"], 1.0);
        assert!(result["summary"]["structured_response_success_rate"].is_null());
    }
}

/// The first successful target survives failure or cancellation of the next task.
#[test]
fn incomplete_and_cancelled_replies_do_not_create_dummy_chapters() {
    for (event, outcome) in [
        ("disconnect", "partial"),
        ("refusal", "partial"),
        ("cancel", "cancelled"),
        ("timeout", "partial"),
    ] {
        let mut lines: Vec<Value> = fixture("two-chapters.jsonl")
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        lines[1]["events"] = json!([{"elapsed_ms":2,"event":{"kind":event}}]);
        let result = run(&format!("{}\n{}", lines[0], lines[1]), true);
        assert_eq!(result["status"], outcome);
        assert_eq!(result["completed_tasks"], 1);
        assert_eq!(result["outputs"]["manuscript_paths"].as_array().unwrap().len(), 1);
        assert_eq!(result["live_calls"], 0);
    }
}

/// A repair consumes the next named attempt and can only count as recovered.
#[test]
fn retry_does_not_inflate_first_pass_success() {
    let mut lines: Vec<Value> = fixture("two-chapters.jsonl")
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let mut retry = lines[1].clone();
    retry["attempt_index"] = json!(2);
    retry["expected_request_digest"] =
        json!(storytelling_ai_canvas_lib::services::ai_harness::request_identity::fingerprint(&(
            lines[1]["expected_request_digest"].as_str().unwrap(),
            "repair-structure-v1"
        ))
        .unwrap());
    lines[1]["events"] = json!([{"elapsed_ms":2,"event":{"kind":"frame","text":"not-json"}},
        {"elapsed_ms":3,"event":{"kind":"end"}}]);
    let result = run(&format!("{}\n{}\n{}", lines[0], lines[1], retry), true);
    assert_eq!(result["completed_tasks"], 2);
    assert_eq!(result["recorded_replies"], 3);
    assert_eq!(result["retries"], 1);
    assert_eq!(result["repair_requests"], 1);
    assert_eq!(result["replay_structured"]["first_pass_rate"], 0.5);
    assert_eq!(result["replay_structured"]["recovered_rate"], 0.5);
}
