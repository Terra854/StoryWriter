//! Local relationship fixtures exercise real IDs, stored dates and the shared evidence policy.
use super::*;
use crate::services::project_store::project_lifecycle::create_project;

/// No inverse connection is stored on the second entry.
fn fixture() -> (tempfile::TempDir, Request) {
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Insights").unwrap();
    let root = Path::new(&project.path);
    for id in ["source", "target", "observer"] {
        let entry = json!({"id":id,"project_id":project.id,"name":id,"category_id":"people",
            "aliases":[],"status":"draft","summary":"private","pinned":false,
            "notes_path":format!("world/entries/{id}.md")});
        fs::write(root.join(format!("world/entries/{id}.json")), entry.to_string()).unwrap();
        fs::write(root.join(format!("world/entries/{id}.md")), "private world notes").unwrap();
    }
    let request = Request {
        project_id: project.id.to_string(),
        resolved_root: root.canonicalize().unwrap().to_string_lossy().into_owned(),
        project_path: project.path,
        cutoff: None,
        cutoff_order: None,
        viewpoint_id: None,
    };
    (temp, request)
}

/// The author added a forward edge with a known start and a later expiry.
fn claim(id: &str) -> Value {
    json!({"id":id,"entry_id":"source","predicate":"policy","value":"cooperation","source":"author",
        "status":"accepted","valid_from":5,"valid_from_order":0,"valid_to":11,"confidence":1.0,
        "story_context":{"relationships":[{"entry_id":"target","label":"protects"}]}})
}

/// Write all sibling claims at once, including invisible competing facts.
fn save(request: &Request, rows: &[Value]) {
    fs::write(
        Path::new(&request.project_path).join("world/entries/source.facts.jsonl"),
        rows.iter().map(Value::to_string).collect::<Vec<_>>().join("\n"),
    )
    .unwrap()
}

/// A scene's date and observer are independent of narrative order. Expiration is inclusive.
#[test]
fn dated_edges_have_exact_source_and_never_infer_reciprocity() {
    let (_temp, mut request) = fixture();
    save(&request, &[claim("local")]);
    request.cutoff = Some(5);
    request.cutoff_order = Some(0);
    let output = read(&request).unwrap();
    let rows = output["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["anchor"]["source"]["document_id"], "source");
    assert_eq!(rows[0]["anchor"]["field"], "local");
    assert_eq!(rows[0]["anchor"]["quote"], "policy: cooperation");
    assert_eq!(rows[0]["target_id"], "target");
    assert!(rows[0]["to"].is_null());
    assert!(!output.to_string().contains("private world notes"));
    request.cutoff_order = None;
    request.cutoff = Some(11);
    assert_eq!(read(&request).unwrap()["rows"][0]["to"], 11);
    request.cutoff = Some(12);
    assert_eq!(read(&request).unwrap()["rows"], json!([]));
}

/// An opponent's private, unlinked claim cannot be dropped before dispute classification.
#[test]
fn hidden_competitor_cannot_turn_a_dispute_into_a_relationship() {
    let (_temp, mut request) = fixture();
    let mut hidden = claim("other");
    hidden["value"] = json!("opposition");
    hidden["story_context"] = json!({"known_by":[{"entry_id":"observer","learned_year":9}]});
    save(&request, &[claim("local"), hidden]);
    assert_eq!(read(&request).unwrap()["rows"][0]["classification"], "disputed");
    request.cutoff = Some(7);
    request.viewpoint_id = Some("target".into());
    let output = read(&request).unwrap();
    assert_eq!(output["rows"], json!([]));
    assert!(!output.to_string().contains("opposition"));
}

/// Future knowledge, damaged links and stale owners grant no authority.
#[test]
fn knowledge_order_and_deleted_target_fail_closed() {
    let (_temp, mut request) = fixture();
    let mut fact = claim("local");
    fact["story_context"]["known_by"] =
        json!([{"entry_id":"observer","learned_year":6,"learned_order":1}]);
    save(&request, &[fact]);
    request.cutoff = Some(6);
    request.cutoff_order = Some(0);
    request.viewpoint_id = Some("observer".into());
    assert_eq!(read(&request).unwrap()["rows"], json!([]));
    request.cutoff_order = Some(1);
    assert_eq!(read(&request).unwrap()["rows"][0]["label"], "protects");
    fs::remove_file(Path::new(&request.project_path).join("world/entries/target.json")).unwrap();
    assert_eq!(read(&request).unwrap()["rows"], json!([]));
    request.cutoff = None;
    request.cutoff_order = None;
    request.viewpoint_id = None;
    assert_eq!(read(&request).unwrap()["rows"][0]["classification"], "invalid");
    request.project_id = "unrelated".into();
    assert!(read(&request).is_err());
}

/// A fact beyond the owner limit could dispute every earlier claim, so skip the whole owner.
#[test]
fn never_treat_a_bounded_prefix_of_an_owner_as_complete() {
    let (_temp, request) = fixture();
    let rows = (0..257).map(|i| claim(&format!("f{i}"))).collect::<Vec<_>>();
    save(&request, &rows);
    let output = read(&request).unwrap();
    assert_eq!(output["rows"], json!([]));
    assert_eq!(output["checked"], 2);
    assert_eq!(output["total"], 3);
}
