//! Isolated author workflows across chapter ownership, project files and structural history.
#[path = "scene_structure/ownership.rs"]
mod ownership;

use std::path::Path;
use storytelling_ai_canvas_lib::{
    models::{
        document_store_create_chapters::CreateChapterRequest,
        document_store_create_stories::CreateStoryRequest,
        document_store_delete_documents::DeleteDocumentRequest,
        import_export::ExportProjectContentRequest,
    },
    services::{
        document_store::{
            create_chapters::create_chapter, create_stories::create_story,
            delete_documents::delete_document, trash,
        },
        import_export::project_content::export_project_content,
        project_store::project_lifecycle::{create_project, read_workspace},
    },
};

/// A restored position may be occupied. Project a deterministic, strictly ordered list on every open.
#[test]
fn restored_slots_and_duplicate_export_ids_are_safe() -> Result<(), String> {
    let tmp = tempfile::tempdir().unwrap();
    let p = create_project(tmp.path(), "Audit")?.path;
    let root = Path::new(&p);
    let add = |title: &str| {
        create_chapter(CreateChapterRequest {
            project_path: p.clone(),
            story_id: Some("story-main".into()),
            title: title.into(),
            kind: "chapter".into(),
            status: "draft".into(),
        })
    };
    let b = add("B")?.document;
    delete_document(DeleteDocumentRequest {
        project_path: p.clone(),
        story_id: b.story_id.clone(),
        document_id: b.id.clone(),
    })?;
    add("C")?;
    let restored = trash::restore(root, &trash::list(root)?[0].id)?;
    assert!(restored
        .documents
        .windows(2)
        .all(|pair| pair[0].display_order < pair[1].display_order));
    assert_eq!(read_workspace(root)?.documents, restored.documents);
    create_story(CreateStoryRequest {
        project_path: p.clone(),
        name: "Second".into(),
        kind: "story".into(),
        status: "draft".into(),
        timeline_anchor: None,
        logline: String::new(),
    })?;
    let mut request = ExportProjectContentRequest {
        project_path: p.clone(),
        target_path: tmp.path().join("out").to_string_lossy().into_owned(),
        include_manuscripts: true,
        include_world_entries: false,
        story_ids: vec![],
        document_ids: vec!["chapter-1".into()],
        world_entry_ids: vec![],
    };
    assert!(export_project_content(request.clone()).is_err());
    request.story_ids.push("story-main".into());
    assert_eq!(export_project_content(request)?.exported_files.len(), 1);
    Ok(())
}

use serde_json::{json, Value};
use storytelling_ai_canvas_lib::services::{
    document_store::{
        scene_history::review,
        scenes::{read_story, Chapter},
    },
    project_store::{
        backup::{create_backup, restore_backup},
        project_lifecycle::save_versioned_document,
    },
};

/// Supply the exact owner versions seen before preview, never a fresh guard at apply time.
fn request(root: &Path, action: Value, ids: &[&str]) -> Value {
    let story = "story-main";
    let guards = ids
        .iter()
        .map(|id| json!({"id":id,"version":Chapter::load(root,story,id).unwrap().version()}))
        .collect::<Vec<_>>();
    json!({"story":story,"project":read_workspace(root).unwrap().project_id,"guards":guards,"action":action})
}

/// Confirm a reviewed change using the preview returned for the same intent.
fn apply(root: &Path, req: &Value) -> Result<Value, String> {
    let preview = review(root, req, None)?;
    review(root, req, Some(preview["token"].as_str().unwrap()))
}

/// A dated plan belongs to its passage across ordinary saves, conflicts and backup copies.
#[test]
fn plan_review_preserves_identity_and_unresolved_anchors() -> Result<(), String> {
    let tmp = tempfile::tempdir().unwrap();
    let p = create_project(tmp.path(), "Scenes")?.path;
    let root = Path::new(&p);
    let path = root.join("stories/story-main/manuscript/chapter-1.md");
    std::fs::write(&path, "First\r\n---\r\nFlood").unwrap();
    let req = request(
        root,
        json!({"kind":"plan","index":1,"plan":{"title":"Before","year":1205,"notes":"Private"}}),
        &["chapter-1"],
    );
    let preview = review(root, &req, None)?;
    let original = Chapter::load(root, "story-main", "chapter-1")?;
    assert!(!original.raw.contains("Before"));
    let change = review(root, &req, Some(preview["token"].as_str().unwrap()))?;
    assert_eq!(change["documents"][0]["content"], original.body);
    assert!(review(root, &req, Some(preview["token"].as_str().unwrap())).is_err());
    let project = read_workspace(root)?.project_id;
    let snapshot = || read_story(root, &project, "story-main");
    let first = snapshot()?;
    let record = &first["chapters"][0]["records"][0];
    assert_eq!(record["index"], 1);
    assert_eq!(record["plan"]["year"], 1205);
    let backup = tmp.path().join("backup");
    create_backup(root, &backup)?;
    let copy = tmp.path().join("restored");
    restore_backup(&backup, &copy)?;
    let undo =
        request(&copy, json!({"kind":"undo","group":first["history"][0]["id"]}), &["chapter-1"]);
    apply(&copy, &undo)?;
    assert_eq!(Chapter::load(&copy, "story-main", "chapter-1")?.raw, original.raw);
    let edit = |text: &str| {
        save_versioned_document(
            root,
            "story-main",
            "chapter-1",
            text,
            None,
            "manual",
            "test",
            Some(&Chapter::load(root, "story-main", "chapter-1")?.version()),
        )
    };
    edit("A new paragraph.\nFirst\r\n---\r\nFlood")?;
    assert_eq!(snapshot()?["chapters"][0]["records"][0]["id"], record["id"]);
    edit("Flood\n---\nFlood")?;
    assert_eq!(snapshot()?["chapters"][0]["records"][0]["index"], Value::Null);
    Ok(())
}

/// Move a dated quoted scene, reopen both files, then reverse via the immutable group.
#[test]
fn move_keeps_quotes_and_history_together() -> Result<(), String> {
    let tmp = tempfile::tempdir().unwrap();
    let p = create_project(tmp.path(), "Moves")?.path;
    let root = Path::new(&p);
    let b = create_chapter(CreateChapterRequest {
        project_path: p.clone(),
        story_id: Some("story-main".into()),
        title: "Second".into(),
        kind: "chapter".into(),
        status: "draft".into(),
    })?
    .document
    .id;
    let path = root.join("stories/story-main/manuscript/chapter-1.md");
    std::fs::write(&path, "First\r\n\r\n---\r\n\r\n🌖 Flood  \r\n").unwrap();
    let json_path = path.with_extension("json");
    let mut raw: Value = serde_json::from_slice(&std::fs::read(&json_path).unwrap()).unwrap();
    raw["extension"] = json!({"keep":true});
    let start = "First\r\n\r\n---\r\n\r\n🌖 ".len();
    raw["entity_links"] = json!([{"id":"link","document_id":"chapter-1","entry_id":"absent","range_start":start,"range_end":start+5,"text":"Flood"}]);
    std::fs::write(&json_path, raw.to_string()).unwrap();
    let plan = request(
        root,
        json!({"kind":"plan","index":1,"plan":{"year":-10,"title":"Then"}}),
        &["chapter-1"],
    );
    apply(root, &plan)?;
    let original = Chapter::load(root, "story-main", "chapter-1")?;
    let other = Chapter::load(root, "story-main", &b)?;
    let req = request(root, json!({"kind":"move","index":1,"to":0}), &["chapter-1", &b]);
    let preview = review(root, &req, None)?;
    assert_eq!(original.version(), Chapter::load(root, "story-main", "chapter-1")?.version());
    std::fs::write(root.join(format!("stories/story-main/manuscript/{b}.md")), "External").unwrap();
    assert!(review(root, &req, Some(preview["token"].as_str().unwrap())).is_err());
    assert_eq!(original.version(), Chapter::load(root, "story-main", "chapter-1")?.version());
    std::fs::write(root.join(format!("stories/story-main/manuscript/{b}.md")), "").unwrap();
    let result = apply(root, &req)?;
    assert_eq!(result["documents"][1]["content"], "🌖 Flood  ");
    let link = &result["documents"][1]["entity_links"][0];
    assert_eq!(link["range_start"], 3);
    assert_eq!(link["anchor"]["source"]["document_id"], b);
    let view = read_story(root, req["project"].as_str().unwrap(), "story-main")?;
    assert_eq!(view["chapters"][1]["records"][0]["plan"]["year"], -10);
    let group = view["history"].as_array().unwrap().iter().find(|g| g["kind"] == "move").unwrap();
    let undo = request(root, json!({"kind":"undo","group":group["id"]}), &["chapter-1", &b]);
    apply(root, &undo)?;
    assert_eq!(original.version(), Chapter::load(root, "story-main", "chapter-1")?.version());
    assert_eq!(other.version(), Chapter::load(root, "story-main", &b)?.version());
    let file = root.join(format!("revisions/patches/{}.scene.json", group["id"].as_str().unwrap()));
    std::fs::write(file, "{}").unwrap();
    assert!(
        read_story(root, req["project"].as_str().unwrap(), "story-main")?["warning"].is_string()
    );
    Ok(())
}

/// Split positions are raw UTF-16. Dragging or selecting a destination uses a final zero-based index.
#[test]
fn split_reorder_merge_and_add_are_lossless() -> Result<(), String> {
    let tmp = tempfile::tempdir().unwrap();
    let p = create_project(tmp.path(), "Split")?.path;
    let root = Path::new(&p);
    let act = |action| apply(root, &request(root, action, &["chapter-1"]));
    act(json!({"kind":"create","text":"🌖 Night\nDay"}))?;
    assert!(act(json!({"kind":"split","index":0,"at":1})).is_err());
    act(json!({"kind":"split","index":0,"at":9}))?;
    let moved = act(json!({"kind":"move","index":1,"to":0}))?;
    assert!(moved["documents"][0]["content"].as_str().unwrap().starts_with("Day"));
    let merged = act(json!({"kind":"merge","index":0}))?;
    assert_eq!(merged["documents"][0]["scene_count"], 1);
    assert_eq!(merged["documents"][0]["word_count"], 2);
    assert!(act(json!({"kind":"move","index":0,"to":3})).is_err());
    Ok(())
}

/// Planning a future passage must not create prose or adopt a subsequently inserted scene.
#[test]
fn planned_work_requires_explicit_assignment_and_stays_private() -> Result<(), String> {
    let tmp = tempfile::tempdir().unwrap();
    let p = create_project(tmp.path(), "Planned")?.path;
    let root = Path::new(&p);
    let project = read_workspace(root)?.project_id;
    let snapshot = || read_story(root, &project, "story-main");
    let change = |action| apply(root, &request(root, action, &["chapter-1"]));
    change(json!({"kind":"plan","unwritten":true,"title":"Private working title"}))?;
    let first = snapshot()?;
    let record = &first["chapters"][0]["records"][0];
    assert_eq!(record["index"], Value::Null);
    assert_eq!(first["chapters"][0]["body"], "");
    change(json!({"kind":"create","text":"A"}))?;
    change(json!({"kind":"plan","index":0,"reassign":record["id"]}))?;
    let bound = snapshot()?;
    assert_eq!(bound["chapters"][0]["records"][0]["id"], record["id"]);
    assert_eq!(bound["chapters"][0]["records"][0]["index"], 0);
    let path = root.join("stories/story-main/manuscript/chapter-1.md");
    std::fs::write(&path, "An unrelated scene").unwrap();
    assert_eq!(snapshot()?["chapters"][0]["records"][0]["index"], Value::Null);
    let raw = path.with_extension("json");
    let mut data: Value = serde_json::from_str(&std::fs::read_to_string(&raw).unwrap()).unwrap();
    data["scene_structure"]["records"][0]["plan"]["participants"] = json!({});
    std::fs::write(raw, data.to_string()).unwrap();
    let damaged = snapshot()?;
    assert!(damaged["chapters"][0]["warning"].is_string());
    assert_eq!(damaged["chapters"][0]["body"], "An unrelated scene");
    Ok(())
}

/// The first page excludes history and rejects foreign, repeated and oversized owner batches.
#[test]
fn bounded_scene_batches_and_verified_history() -> Result<(), String> {
    use storytelling_ai_canvas_lib::services::document_store::{
        scene_history::history_page, scenes::read_batch,
    };
    let tmp = tempfile::tempdir().unwrap();
    let p = create_project(tmp.path(), "Batch")?.path;
    let root = Path::new(&p);
    let project = read_workspace(root)?.project_id;
    let story = "story-main";
    let ids = vec![String::from("chapter-1")];
    let body = "The quiet harbor.\r\n".repeat(3000);
    std::fs::write(root.join("stories/story-main/manuscript/chapter-1.md"), &body).unwrap();
    assert!(read_batch(root, "foreign", story, &ids, true).is_err());
    assert!(read_batch(root, &project, story, &[ids[0].clone(), ids[0].clone()], true).is_err());
    assert!(read_batch(
        root,
        &project,
        story,
        &(0..25).map(|n| n.to_string()).collect::<Vec<_>>(),
        false
    )
    .is_err());
    let page = read_batch(root, &project, story, &ids, true)?;
    assert_eq!(page["chapters"][0]["body"], body);
    assert_eq!(page["owners"][0], ids[0]);
    assert!(page.get("history").is_none());
    let req =
        request(root, json!({"kind":"plan","index":0,"plan":{"title":"Arrival"}}), &["chapter-1"]);
    apply(root, &req)?;
    let page = history_page(root, &project, story, 0)?;
    let id = page["history"][0]["id"].as_str().unwrap();
    let patches = root.join("revisions/patches");
    let raw = std::fs::read_to_string(patches.join(format!("{id}.scene.json"))).unwrap();
    assert!(raw.len() < body.len() / 2);
    assert!(serde_json::from_str::<Value>(&raw).unwrap()["before"][0].get("body").is_none());
    // A legacy full image remains reversible alongside a damaged unrelated record.
    let mut legacy: Value = serde_json::from_str(&raw).unwrap();
    legacy["before"][0]["body"] = json!(body);
    legacy["before"][0].as_object_mut().unwrap().remove("body_version");
    let encoded = legacy.to_string();
    let old =
        storytelling_ai_canvas_lib::services::project_store::atomic_write::disk_version(&[Some(
            &encoded,
        )]);
    std::fs::write(patches.join(format!("{old}.scene.json")), encoded).unwrap();
    for n in 0..21 {
        std::fs::write(patches.join(format!("{n}.scene.json")), "bad").unwrap();
    }
    let page = history_page(root, &project, story, 0)?;
    assert!(page["warning"].is_string());
    assert_eq!(page["next"], 20);
    let tail = history_page(root, &project, story, 20)?;
    assert_eq!(
        page["history"].as_array().unwrap().len() + tail["history"].as_array().unwrap().len(),
        2
    );
    apply(root, &request(root, json!({"kind":"undo","group":old}), &["chapter-1"]))?;
    assert_eq!(Chapter::load(root, story, "chapter-1")?.body, body);
    Ok(())
}
