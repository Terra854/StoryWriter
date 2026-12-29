//! Exercise the recovery boundary without depending on installed projects or private app settings.
use super::*;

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
    let start = serde_json::json!({"action":"begin","projectPath":project.path,
        "resolvedRoot":root,"projectId":project.id,"batch":batch});
    dispatch(private.path(), serde_json::from_value(start).unwrap()).unwrap();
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
