//! Evidence and reviewer lifecycle tests. No receiver or project in these cases is a real author.
use serde_json::{json, Value};
use std::{fs, path::Path};
use storytelling_ai_canvas_lib::{
    models::stress_runner_story_quality::{CaseEvidence, EvidenceFinding},
    services::stress_runner::story_quality::{
        blind_close, blind_create, blind_vote, score_evidence,
    },
};

/// Shared artificial inputs contain expected answers only for the evaluation stage.
#[path = "../support/held_out.rs"]
mod held_out;
use held_out::report;

/// Repeat reports do not increase distinct hits. False spans are unsupported even when the key matches.
#[test]
fn distinct_evidence_metrics_and_no_invented_rates() {
    let mut input = CaseEvidence {
        expected: vec![],
        reported: vec![],
        protected: vec![],
        proposed_edits: 0,
        valid_edits: 0,
    };
    let empty = score_evidence(&input, "").unwrap();
    assert_eq!(
        (empty.precision.rate, empty.recall.rate, empty.valid_edits.rate, empty.preserved.rate),
        (None, None, None, None)
    );
    let hit =
        EvidenceFinding { key: "time".into(), spans: vec![("a".into(), 0, 2), ("b".into(), 5, 8)] };
    let mut wrong = hit.clone();
    wrong.spans[0].2 = 7;
    input.expected.push(hit.clone());
    input.reported = vec![hit.clone(), hit, wrong];
    input.protected = vec!["keep".into(), "missing".into()];
    input.proposed_edits = 4;
    input.valid_edits = 3;
    let scores = score_evidence(&input, "keep").unwrap();
    assert_eq!(scores.precision.rate, Some(1.0 / 3.0));
    assert_eq!(scores.recall.rate, Some(1.0));
    assert_eq!(scores.unsupported, ["time"]);
    assert_eq!(scores.preserved.rate, Some(0.5));
    assert_eq!(scores.valid_edits.rate, Some(0.75));
}

/// Reviewer packets omit every identifying field, status, metric and path, and contain no key.
#[test]
fn ballot_is_masked_single_use_and_immutable_after_close() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let a = report(root, "reference", false);
    let b = report(root, "experiment", true);
    let created = blind_create(&a, &b, "prompt_revision", root).unwrap();
    let path = Path::new(created["session"].as_str().unwrap());
    let body = fs::read_to_string(created["packet"].as_str().unwrap()).unwrap();
    for secret in [
        "reference",
        "experiment",
        "hidden_model",
        "prompt_revision",
        "chapter-1",
        "elapsed_ms",
        "retries",
        "lock_open",
    ] {
        assert!(!body.contains(secret));
    }
    let packet: Value = serde_json::from_str(&body).unwrap();
    let id = packet["pairs"][0]["case_id"].as_str().unwrap();
    assert!(blind_vote(path, "unknown", "r01", "a").is_err());
    assert!(blind_vote(path, id, "r01", "invalid").is_err());
    assert_eq!(blind_vote(path, id, "r01", "a").unwrap(), json!({"accepted":true}));
    assert!(blind_vote(path, id, "r01", "b").is_err());
    for (code, choice) in [("r02", "b"), ("r03", "tie"), ("r04", "insufficient")] {
        blind_vote(path, id, code, choice).unwrap();
    }
    let closed = blind_close(path).unwrap();
    assert_eq!(closed["total_votes"], 4);
    assert_eq!(closed["sample_size"], 2);
    assert_eq!(closed["ties"], 1);
    assert_eq!(closed["abstentions"], 1);
    assert_eq!(closed["baseline_votes"], 1);
    assert_eq!(closed["candidate_votes"], 1);
    assert!(closed["preference_winner"].is_null());
    assert!(blind_vote(path, id, "r05", "a").is_err());
    assert_eq!(blind_close(path).unwrap(), closed);
    let no_votes = blind_create(&a, &b, "prompt_revision", root).unwrap();
    let summary = blind_close(Path::new(no_votes["session"].as_str().unwrap())).unwrap();
    assert_eq!(summary["sample_size"], 0);
    assert!(summary["preference_winner"].is_null());
    let changed = blind_create(&a, &b, "prompt_revision", root).unwrap();
    fs::write(root.join("reference/stories/chapter-1.md"), "different").unwrap();
    assert!(blind_close(Path::new(changed["session"].as_str().unwrap())).is_err());
}

/// A stale or edited packet cannot be voted on, even by an otherwise valid reviewer.
#[test]
fn changed_packet_and_private_projects_fail_closed() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let a = report(root, "reference", false);
    let b = report(root, "experiment", true);
    let created = blind_create(&a, &b, "prompt_revision", root).unwrap();
    let session = Path::new(created["session"].as_str().unwrap());
    let packet = Path::new(created["packet"].as_str().unwrap());
    let before = fs::read(session.join("private/session.json")).unwrap();
    let contents: Value = serde_json::from_slice(&fs::read(packet).unwrap()).unwrap();
    let id = contents["pairs"][0]["case_id"].as_str().unwrap();
    fs::write(packet, "{}").unwrap();
    assert!(blind_vote(session, id, "reviewer", "b").is_err());
    assert_eq!(before, fs::read(session.join("private/session.json")).unwrap());
    fs::write(root.join("reference/storywriter.project.json"), r#"{"is_test_artifact":false}"#)
        .unwrap();
    assert!(blind_create(&a, &b, "prompt_revision", root).is_err());
}
