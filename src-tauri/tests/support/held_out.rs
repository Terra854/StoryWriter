//! Build tiny synthetic operator reports and independently located test-artifact prose.
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Produce an operator report and a disposable, marked synthetic project with independently
/// located prose files. The evidence answers stay in the scoring stage only.
pub fn report(root: &Path, name: &str, candidate: bool) -> PathBuf {
    let project = root.join(name);
    fs::create_dir_all(project.join("stories")).unwrap();
    fs::create_dir_all(root.join("reports")).unwrap();
    fs::write(project.join("storywriter.project.json"), r#"{"is_test_artifact":true}"#).unwrap();
    let held: Value =
        serde_json::from_str(include_str!("../../../tests/fixtures/stress/replay/held-out.json"))
            .unwrap();
    let mut evidence = json!({});
    let mut files = json!({});
    for case in held["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let correct = case[if candidate { "candidate" } else { "baseline" }] == "supported";
        let mut claims = case["expected"].clone();
        if !correct {
            claims[0]["spans"][0][1] = json!(2);
        }
        evidence[id] = json!({"expected":case["expected"],"reported":claims,"protected":case["protected"],"proposed_edits":1,"valid_edits":1});
        let relative = format!("stories/{id}.md");
        fs::write(
            project.join(&relative),
            if candidate {
                "The water rose. Preserve the red door."
            } else {
                "The water fell. Preserve the red door."
            },
        )
        .unwrap();
        files[id] = json!(relative);
    }
    let path = root.join("reports").join(format!("{name}.json"));
    let body = json!({"schema_version":1,"mode":"replay","synthetic_inputs":true,"status":"completed",
        "scenario_revision":"scene-1","source_revision":"src","evidence_revision":"truth","scoring_revision":"score",
        "prompt_revision":name,"retrieval_policy":"fixed","model_identity":"hidden_model","settings_revision":"stable","route_mode":"direct",
        "project_path":project,"case_outputs":files,"requested_tasks":3,"completed_tasks":3,"retries":0,"elapsed_ms":20,"usage":null,"case_evidence":evidence});
    fs::write(&path, serde_json::to_vec(&body).unwrap()).unwrap();
    path
}
