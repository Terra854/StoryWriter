//! Synthetic saved facts exercise the same bounded snapshot and selection that the timeline reads.
use super::*;
use crate::services::project_store::project_lifecycle::create_project;
use std::fs;

/// Distinguish the focus of a lane from the viewpoint observing that entry.
fn fixture() -> (tempfile::TempDir, Request) {
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Lanes").unwrap();
    let root = Path::new(&project.path);
    for id in ["castle", "guard", "rumor"] {
        let entry = json!({"id":id,"project_id":project.id,"name":id,"category_id":"people",
            "aliases":[],"status":"draft","summary":"private","pinned":false,
            "notes_path":format!("world/entries/{id}.md")});
        fs::write(root.join(format!("world/entries/{id}.json")), entry.to_string()).unwrap();
        fs::write(root.join(format!("world/entries/{id}.md")), "private notes").unwrap();
    }
    (
        temp,
        Request {
            project_id: project.id.to_string(),
            resolved_root: root.canonicalize().unwrap().to_string_lossy().into_owned(),
            project_path: project.path,
            entry_ids: vec!["castle".into()],
            year: 8,
            cutoff_order: Some(2),
            viewpoint_id: Some("guard".into()),
        },
    )
}

/// Give each claim a distinct predicate unless a test deliberately introduces a conflict.
fn claim(id: &str) -> Value {
    json!({"id":id,"entry_id":"castle","predicate":id,"value":"open","source":"author",
        "status":"accepted","valid_from":5,"valid_to":12,"confidence":1.0})
}

/// Store all sibling claims so a withheld competitor cannot incorrectly prove authority.
fn save(request: &Request, owner: &str, rows: &[Value]) {
    fs::write(
        Path::new(&request.project_path).join(format!("world/entries/{owner}.facts.jsonl")),
        rows.iter().map(Value::to_string).collect::<Vec<_>>().join("\n"),
    )
    .unwrap()
}

/// Check the inclusive learning boundary and ensure neither notes nor future wording escape.
#[test]
fn distinguishes_confirmed_unrestricted_and_withheld_without_returning_hidden_text() {
    let (_temp, mut request) = fixture();
    let mut known = claim("key");
    known["story_context"] =
        json!({"known_by":[{"entry_id":"guard","learned_year":8,"learned_order":2}]});
    let mut future = claim("private future");
    future["valid_from"] = json!(9);
    let mut unknown = claim("private undated");
    unknown["valid_from"] = Value::Null;
    unknown["valid_to"] = Value::Null;
    let mut proposed = claim("private proposal");
    proposed["status"] = json!("proposed");
    save(&request, "castle", &[known, claim("door"), future, unknown, proposed]);
    let data = read(&request).unwrap();
    let lane = &data["lanes"][0];
    assert_eq!(lane["rows"][0]["known"], true);
    assert_eq!(lane["rows"][0]["anchor"]["field"], "key");
    assert_eq!(lane["rows"][0]["anchor"]["quote"], "key: open");
    assert_eq!(lane["rows"][1]["known"], false);
    assert_eq!(lane["withheld"]["future"], 1);
    assert_eq!(lane["withheld"]["unknown_time"], 1);
    assert_eq!(lane["withheld"]["proposed"], 1);
    assert!(!data.to_string().contains("private"));
    assert!(!data.to_string().contains("valid_to"));
    request.cutoff_order = Some(1);
    let data = read(&request).unwrap();
    assert_eq!(data["lanes"][0]["withheld"]["not_known"], 1);
    assert!(!data.to_string().contains("key: open"));
    request.cutoff_order = None;
    request.viewpoint_id = None;
    assert_eq!(read(&request).unwrap()["lanes"][0]["rows"].as_array().unwrap().len(), 1);
}

/// Hidden claims still participate in disputes. A missing cause cannot prove an effect.
#[test]
fn rejects_unverified_owners_and_preserves_disputes_and_broken_dependency_exclusions() {
    let (_temp, mut request) = fixture();
    let mut contested = claim("other");
    contested["predicate"] = json!("door");
    contested["value"] = json!("closed");
    contested["story_context"] = json!({"known_by":[{"entry_id":"guard","learned_year":9}]});
    let mut linked = claim("wall");
    linked["story_context"] = json!({"caused_by":[{"entry_id":"rumor","fact_id":"key"}]});
    let mut cause = claim("key");
    cause["entry_id"] = json!("rumor");
    save(&request, "rumor", &[cause]);
    save(&request, "castle", &[claim("door"), contested, linked]);
    let output = read(&request).unwrap();
    assert_eq!(output["lanes"][0]["withheld"]["disputed"], 2);
    assert_eq!(output["lanes"][0]["rows"][0]["anchor"]["quote"], "wall: open");
    save(&request, "rumor", &[]);
    let output = read(&request).unwrap();
    assert_eq!(output["lanes"][0]["withheld"]["invalid"], 1);
    assert_eq!(output["lanes"][0]["rows"], json!([]));
    request.viewpoint_id = Some("../guard".into());
    assert!(read(&request).is_err());
    request.viewpoint_id = None;
    request.resolved_root.push_str("/copy");
    assert!(read(&request).is_err());
}

/// An input cap drops the entire owner, while an output cap counts excluded excerpts.
#[test]
fn skips_oversized_owners_whole_and_reports_output_limits() {
    let (_temp, mut request) = fixture();
    request.entry_ids.push("rumor".into());
    let facts = (0..257).map(|id| claim(&id.to_string())).collect::<Vec<_>>();
    save(&request, "castle", &facts);
    let data = read(&request).unwrap();
    assert_eq!(data["lanes"].as_array().unwrap().len(), 1);
    assert_eq!(data["lanes"][0]["id"], "rumor");
    assert_eq!(data["skipped"], json!(["castle"]));
    save(&request, "castle", &facts[..MAX_ROWS + 1]);
    assert_eq!(read(&request).unwrap()["lanes"][0]["omitted"], 1);
    request.entry_ids = vec!["castle".into(); MAX_LANES + 1];
    assert!(read(&request).is_err());
}
