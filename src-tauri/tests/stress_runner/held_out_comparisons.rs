//! Hold all but the declared variable fixed across the same withheld cases.
use serde_json::{json, Value};
use std::{fs, path::Path};
use storytelling_ai_canvas_lib::services::stress_runner::story_quality::{
    blind_close, blind_create, blind_vote, compare_reports,
};
/// Shared artificial inputs contain expected answers only for the evaluation stage.
#[path = "../support/held_out.rs"]
mod held_out;
use held_out::report;

/// Verify every declared case outcome and reject changed evaluation rules and source material.
#[test]
fn comparisons_separate_gains_ties_regressions_and_reject_changed_truth() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let a = report(root, "reference", false);
    let b = report(root, "experiment", true);
    let result = compare_reports(&a, &b, "prompt_revision").unwrap();
    let expected: Value =
        serde_json::from_str(include_str!("../../../tests/fixtures/stress/replay/held-out.json"))
            .unwrap();
    for (row, case) in
        result["cases"].as_array().unwrap().iter().zip(expected["cases"].as_array().unwrap())
    {
        assert_eq!(row["outcome"], case["outcome"]);
    }
    assert_eq!(result["cases"].as_array().unwrap().len(), 3);
    let original: Value = serde_json::from_slice(&fs::read(&b).unwrap()).unwrap();
    for field in [
        "mode",
        "source_revision",
        "scoring_revision",
        "evidence_revision",
        "retrieval_policy",
        "settings_revision",
    ] {
        let mut bad = original.clone();
        bad[field] = json!("changed");
        fs::write(&b, serde_json::to_vec(&bad).unwrap()).unwrap();
        assert!(compare_reports(&a, &b, "prompt_revision").is_err());
        assert!(blind_create(&a, &b, "prompt_revision", root).is_err());
    }
    let mut planted = original.clone();
    planted["case_evidence"]["chapter-1"]["expected"] = json!([]);
    fs::write(&b, serde_json::to_vec(&planted).unwrap()).unwrap();
    assert!(compare_reports(&a, &b, "prompt_revision").is_err());
}

/// Retrieval changes can be judged without altering a scenario or mixing missing pairs into ballots.
#[test]
fn retrieval_comparison_shows_missing_output_and_freezes_votes_without_mutating_inputs() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let a = report(root, "reference", false);
    let b = report(root, "experiment", true);
    let mut candidate: Value = serde_json::from_slice(&fs::read(&b).unwrap()).unwrap();
    candidate["prompt_revision"] = json!("reference");
    candidate["retrieval_policy"] = json!("few");
    candidate["case_outputs"].as_object_mut().unwrap().remove("chapter-3");
    candidate["completed_tasks"] = json!(2);
    candidate["status"] = json!("partial");
    fs::write(&b, serde_json::to_vec(&candidate).unwrap()).unwrap();
    let before = (fs::read(&a).unwrap(), fs::read(&b).unwrap());
    let compare = || compare_reports(&a, &b, "retrieval_policy").unwrap();
    let scores = compare();
    assert_eq!(scores["cases"][2]["outcome"], "regression");
    assert_eq!(scores["candidate"]["completion"]["count"], 2);
    let ballot = blind_create(&a, &b, "retrieval_policy", root).unwrap();
    assert_eq!(ballot["eligible_pairs"], 2);
    assert_eq!(ballot["missing_pairs"], 1);
    let packet: Value =
        serde_json::from_slice(&fs::read(ballot["packet"].as_str().unwrap()).unwrap()).unwrap();
    let path = Path::new(ballot["session"].as_str().unwrap());
    for row in packet["pairs"].as_array().unwrap() {
        let id = row["case_id"].as_str().unwrap();
        let choice = if row["a"].as_str().unwrap().contains("rose") { "a" } else { "b" };
        let receipt = blind_vote(path, id, "r01", choice).unwrap();
        assert_eq!(receipt, json!({"accepted":true}));
    }
    let counts = blind_close(path).unwrap();
    assert_eq!(counts["candidate_votes"], 2);
    assert_eq!(counts["reviewers"], 1);
    assert_eq!(counts["preference_winner"], "candidate");
    assert_eq!(scores, compare());
    assert_eq!(before, (fs::read(a).unwrap(), fs::read(b).unwrap()));
}

/// Invoke the real operator to check masking, redacted diagnostics and exit codes.
#[test]
fn operator_compares_then_seals_a_blind_review_without_revealing_inputs() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let a = report(root, "reference", false);
    let b = report(root, "experiment", true);
    let invoke = |args: &[&str], exit: i32| {
        let output = std::process::Command::new(env!("CARGO"))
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
        assert_eq!(output.status.code(), Some(exit), "{}", String::from_utf8_lossy(&output.stderr));
        for stream in [&output.stdout, &output.stderr] {
            for secret in ["do-not-disclose", "The water", "hidden_model", "Preserve the red door"]
            {
                assert!(!String::from_utf8_lossy(stream).contains(secret));
            }
        }
        if exit == 0 {
            serde_json::from_slice::<Value>(&output.stdout).unwrap()
        } else {
            Value::Null
        }
    };
    let a = a.to_str().unwrap();
    let b = b.to_str().unwrap();
    let compared =
        invoke(&["compare", "--baseline", a, "--candidate", b, "--variable", "prompt_revision"], 0);
    assert_eq!(compared["cases"][1]["outcome"], "regression");
    invoke(&["compare", "--baseline", a, "--candidate", b, "--variable", "do-not-disclose"], 2);
    let created = invoke(
        &[
            "blind-create",
            "--baseline",
            a,
            "--candidate",
            b,
            "--variable",
            "prompt_revision",
            "--output",
            root.to_str().unwrap(),
        ],
        0,
    );
    assert!(created.get("mapping").is_none());
    let session = created["session"].as_str().unwrap();
    let packet: Value =
        serde_json::from_slice(&fs::read(created["packet"].as_str().unwrap()).unwrap()).unwrap();
    assert_eq!(packet.as_object().unwrap().len(), 2);
    let pair = &packet["pairs"][0];
    assert_eq!(pair.as_object().unwrap().len(), 3);
    let id = pair["case_id"].as_str().unwrap();
    let args =
        ["blind-vote", "--session", session, "--case", id, "--reviewer", "r01", "--choice", "tie"];
    assert_eq!(invoke(&args, 0), json!({"accepted":true}));
    invoke(&args, 2);
    let closed = invoke(&["blind-close", "--session", session], 0);
    assert_eq!(closed["mapping"].as_array().unwrap().len(), 3);
    assert_eq!(closed["ties"], 1);
    assert!(closed["preference_winner"].is_null());
}

/// Exercise genuine run reports as well as the tiny held-out evidence matrices above.
/// Only the retrieval selection changes. Whenever both prose artifacts are identical the
/// result must be a tie, even if context selection metadata favors one configuration.
#[test]
fn authentic_synthetic_operator_reports_are_eligible_without_manually_added_evidence() {
    use storytelling_ai_canvas_lib::services::stress_runner::long_form_generation::run_long_form_generation_harness;
    let tmp = tempfile::tempdir().unwrap();
    let run = |index: usize| {
        let mut scenario: Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/stress/long-form-generation-harness.scenario.json"
        ))
        .unwrap();
        scenario["context_combinations"] = json!([scenario["context_combinations"][index].clone()]);
        let request = serde_json::from_value(
            json!({"scenario":scenario,"output_dir":tmp.path(),"max_chapters":1,"max_words":180}),
        )
        .unwrap();
        run_long_form_generation_harness(request).unwrap().outputs.run_report_path
    };
    let a = run(0);
    let b = run(1);
    let scores = compare_reports(Path::new(&a), Path::new(&b), "retrieval_policy").unwrap();
    assert_eq!(scores["cases"][0]["outcome"], "tie");
    let ballot =
        blind_create(Path::new(&a), Path::new(&b), "retrieval_policy", tmp.path()).unwrap();
    assert_eq!(ballot["eligible_pairs"], 1);
    let packet = fs::read_to_string(ballot["packet"].as_str().unwrap()).unwrap();
    for secret in ["pinned-and-automatic", "automatic-only", &a, &b] {
        assert!(!packet.contains(secret));
    }
}
