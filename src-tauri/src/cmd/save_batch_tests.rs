//! Exercise the recovery boundary without depending on installed projects or private app settings.
use super::*;

/// Exercise the durable transitions independently of the new checkpoint admission step.
fn apply(dir: &Path, action: Action) -> Result<History, String> {
    apply_in(dir, action, None)
}

/// Admission uses explicit identities rather than parsing a title or a free-form recovery reason.
fn receipt() -> Receipt {
    serde_json::from_value(serde_json::json!({
        "operation":Uuid::new_v4(),"revision":0,"started":123,
        "targets":[{"id":"s:d","title":"A","storyId":"s","documentId":"d","generation":7,"session":"alpha","expectedVersion":"v1","status":"pending","warning":false},
                   {"id":"world-entry:e","title":"B","entryId":"e","generation":3,"session":"beta","status":"pending","warning":false}]
    })).unwrap()
}

#[test]
fn reopen_and_review_partial_save_without_overwriting_another_window() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mut batch = receipt();
    apply(dir, Action::Begin { batch: batch.clone() }).unwrap();
    batch.revision += 1;
    batch.targets[0].status = Status::Saved;
    batch.targets[0].committed_version = Some("v2".into());
    apply(dir, Action::Update { batch: batch.clone() }).unwrap();
    let rows = apply(dir, Action::List).unwrap();
    assert_eq!(rows.records[0].targets, batch.targets);
    assert!(apply(dir, Action::Dismiss { operation: batch.operation, revision: 0 }).is_err());
    batch.revision += 1;
    batch.targets[0].status = Status::Pending;
    batch.targets[0].committed_version = None;
    assert!(apply(dir, Action::Update { batch: batch.clone() }).is_err());
    apply(dir, Action::Dismiss { operation: batch.operation, revision: 1 }).unwrap();
    assert!(apply(dir, Action::List).unwrap().records.is_empty());
}

#[test]
fn rejects_reassigned_generations_and_unexpected_body_fields() {
    let temp = tempfile::tempdir().unwrap();
    let mut batch = receipt();
    apply(temp.path(), Action::Begin { batch: batch.clone() }).unwrap();
    batch.revision += 1;
    batch.targets[1].generation += 1;
    assert!(apply(temp.path(), Action::Update { batch: batch.clone() }).is_err());
    let mut value = serde_json::to_value(&batch).unwrap();
    value["targets"][0]["content"] = "body".into();
    assert!(serde_json::from_value::<Receipt>(value).is_err());
    let request = serde_json::json!({"projectPath":"x","resolvedRoot":"x","projectId":"y","action":"begin","batch":batch});
    assert!(serde_json::from_value::<Request>(request).is_ok());
}

#[test]
fn unreadable_sibling_cannot_hide_healthy_receipts() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    apply(dir, Action::Begin { batch: receipt() }).unwrap();
    fs::write(dir.join("broken.json"), b"{").unwrap();
    let history = apply(dir, Action::List).unwrap();
    assert_eq!(history.records.len(), 1);
    assert_eq!(history.damaged, 1);
    assert_eq!(fs::read(dir.join("broken.json")).unwrap(), b"{");
}

#[test]
fn reopened_workspace_uses_only_its_own_project_and_resolved_root() {
    use crate::services::project_store::project_lifecycle::create_project;
    let parent = tempfile::tempdir().unwrap();
    let private = tempfile::tempdir().unwrap();
    let project = create_project(parent.path(), "Batch test").unwrap();
    let other = create_project(parent.path(), "Other").unwrap();
    let root = fs::canonicalize(&project.path).unwrap();
    let call = |action: Action| Request {
        project_path: PathBuf::from(&project.path),
        project_id: project.id.to_string(),
        resolved_root: root.clone(),
        action,
    };
    let batch = receipt();
    // Old receipts remain visible but their missing fingerprints must never be invented.
    let key = disk_version(&[Some(&project.id.to_string()), Some(&root.to_string_lossy())]);
    apply(&private.path().join("save-batches").join(key), Action::Begin { batch: batch.clone() })
        .unwrap();
    let mut wrong = call(Action::List);
    wrong.project_id = other.id.to_string();
    assert!(dispatch(private.path(), wrong).is_err());
    let mut redirected = call(Action::List);
    redirected.resolved_root = fs::canonicalize(&other.path).unwrap();
    assert!(dispatch(private.path(), redirected).is_err());
    let rows = dispatch(private.path(), call(Action::List)).unwrap();
    assert_eq!(rows.records[0].targets, batch.targets);
    assert!(!Path::new(&project.path).join("save-batches").exists());
}

/// Simulate an interruption at each acknowledgement boundary using real protected and project files.
#[test]
fn compare_submitted_generation_after_missing_ack_external_edits_and_deletion() {
    use crate::services::project_store::project_lifecycle::{create_project, read_document};
    let tmp = tempfile::tempdir().unwrap();
    let project = create_project(tmp.path(), "Review").unwrap();
    let root = Path::new(&project.path);
    let project_id = project.id.to_string();
    let resolved = root.canonicalize().unwrap();
    let scope = Scope {
        root,
        project: &project_id,
        resolved: &resolved,
        drafts: tmp.path().join("drafts"),
    };
    let dir = tmp.path().join("receipts");
    let before = read_document(root, "story-main", "chapter-1").unwrap();
    let mut batch = receipt();
    batch.targets.truncate(1);
    let t = &mut batch.targets[0];
    t.story_id = Some("story-main".into());
    t.document_id = Some("chapter-1".into());
    t.id = "story-main:chapter-1".into();
    t.title = before.title;
    t.expected_version = before.disk_version.clone();
    let bucket = scope.drafts.join(disk_version(&[Some(&project_id), Some(&t.id)]));
    fs::create_dir_all(&bucket).unwrap();
    let file = bucket.join(format!("{}.json", disk_version(&[Some(&t.session)])));
    let mut live = serde_json::json!({
        "id": t.id, "title": t.title, "content": "private draft\r\n", "diskVersion": t.expected_version,
        "revisionSource": "author"
    });
    let mut protected = live.clone();
    protected["session"] = serde_json::json!(t.session);
    protected["generation"] = serde_json::json!(t.generation);
    protected["projectId"] = serde_json::json!(project_id);
    protected["origin"] = serde_json::json!(root);
    let start = || apply_in(&dir, Action::Begin { batch: batch.clone() }, Some(&scope));
    assert!(start().is_err());
    write_json(&file, &protected).unwrap();
    let mut admitted = start().unwrap().records.remove(0);
    let stored = dir.join(format!("{}.json", admitted.operation));
    assert!(!fs::read_to_string(&stored).unwrap().contains("private draft"));
    let compare = |batch: &Receipt, live: &serde_json::Value| {
        apply_in(
            &dir,
            Action::Compare {
                batch: batch.clone(),
                live: vec![serde_json::from_value(live.clone()).unwrap()],
            },
            Some(&scope),
        )
        .map(|mut report| report.comparisons.remove(0))
    };
    let awaiting = compare(&admitted, &live).unwrap();
    assert!(awaiting.protected.is_some() && awaiting.live_matches && !awaiting.disk_text_matches);
    assert_eq!(awaiting.disk.unwrap().disk_version, before.disk_version);
    let body = root.join("stories/story-main/manuscript/chapter-1.md");
    fs::write(&body, "private draft\r\n").unwrap();
    fs::remove_file(&file).unwrap();
    let matched = compare(&admitted, &live).unwrap();
    assert!(matched.disk_text_matches && matched.protected.is_none());
    assert_eq!(apply(&dir, Action::List).unwrap().records[0].targets[0].status, Status::Pending);
    let old = admitted.clone();
    admitted.revision = 1;
    admitted.targets[0].status = Status::Saved;
    admitted.targets[0].committed_version = matched.disk.unwrap().disk_version;
    apply(&dir, Action::Update { batch: admitted.clone() }).unwrap();
    assert!(compare(&old, &live).is_err());
    live["revisionSource"] = serde_json::json!("different");
    assert!(!compare(&admitted, &live).unwrap().live_matches);
    fs::write(&body, "external").unwrap();
    live["content"] = serde_json::json!("newer typing");
    let changed = compare(&admitted, &live).unwrap();
    assert!(!changed.live_matches && !changed.disk_text_matches);
    assert_eq!(fs::read_to_string(&body).unwrap(), "external");
    fs::remove_file(&body).unwrap();
    assert!(compare(&admitted, &live).unwrap().disk.is_none());
    assert!(!body.exists());
}

/// Sidecar-only edits change the world guard even when the title and notes happen to match.
#[test]
fn world_review_rechecks_facts_and_owner_and_refuses_unrelated_journal_replay() {
    use crate::services::project_store::project_lifecycle::create_project;
    let tmp = tempfile::tempdir().unwrap();
    let project = create_project(tmp.path(), "World review").unwrap();
    let root = Path::new(&project.path);
    let project_id = project.id.to_string();
    let scope = Scope {
        root,
        project: &project_id,
        resolved: &root.canonicalize().unwrap(),
        drafts: tmp.path().join("private"),
    };
    let entries = root.join("world/entries");
    fs::create_dir_all(&entries).unwrap();
    let meta = entries.join("e.json");
    let mut descriptor = serde_json::json!({
        "id":"e","project_id":project_id,"name":"Port","notes_path":"world/entries/e.md",
        "status":"draft","category_id":"places","aliases":[],"summary":"","pinned":false
    });
    write_json(&meta, &descriptor).unwrap();
    fs::write(entries.join("e.md"), "harbor").unwrap();
    let mut legacy = receipt();
    legacy.targets.remove(0);
    let inspect = || scope.compare(legacy.clone(), vec![]).map(|mut rows| rows.remove(0));
    let first = inspect().unwrap();
    assert!(!first.disk_text_matches && !first.live_matches && first.protected.is_none());
    let version = first.disk.unwrap().disk_version;
    fs::write(entries.join("e.facts.jsonl"), "").unwrap();
    assert_ne!(version, inspect().unwrap().disk.unwrap().disk_version);
    descriptor["project_id"] = serde_json::json!("another owner");
    write_json(&meta, &descriptor).unwrap();
    assert!(inspect().unwrap().disk.is_none());
    let journal = root.join("revisions/.pending-editor-save");
    fs::write(&journal, "unpublished").unwrap();
    assert!(inspect().is_err());
    assert_eq!(fs::read_to_string(journal).unwrap(), "unpublished");
}
