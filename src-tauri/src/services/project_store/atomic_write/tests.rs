//! Real on-disk interruption boundaries, reviewed identities and journal integrity.
use super::*;
use crate::cmd::document_store_edit_manuscript_text::edit_manuscript_text_checked;
use crate::models::document_store_edit_manuscript_text::{EditManuscriptTextRequest, SaveGuard};
use crate::services::project_store::{
    manifest_repository::{read_manifest, write_manifest},
    project_lifecycle::{create_project, read_active_document, read_document, read_workspace},
};
use crate::services::revisions::revision_history::{manuscript_target, stage_revision};

/// Capture exactly the guard returned by a desktop open, including the physical directory.
fn request(root: &Path) -> (EditManuscriptTextRequest, SaveGuard) {
    let doc = read_document(root, "story-main", "chapter-1").unwrap();
    let workspace = read_workspace(root).unwrap();
    (
        EditManuscriptTextRequest {
            project_path: workspace.root_path,
            story_id: doc.story_id,
            document_id: doc.document_id,
            content: "Edited text".into(),
            title: Some("Edited title".into()),
            revision_source: None,
            revision_summary: None,
        },
        SaveGuard {
            expected_disk_version: doc.disk_version,
            expected_project_id: Some(workspace.project_id),
            expected_root: Some(workspace.resolved_root),
            ..Default::default()
        },
    )
}

/// A read or a direct Retry can finish the journal without mixing a new body with the
/// previous title. The original request then acknowledges the same single revision.
#[test]
fn partial_save_before_compare_or_retry_is_acknowledged_once() {
    for compare in [false, true] {
        let temp = tempfile::tempdir().unwrap();
        let root = PathBuf::from(create_project(temp.path(), "Interrupted").unwrap().path);
        let (edit, guard) = request(&root);
        let metadata = root.join("stories/story-main/manuscript/chapter-1.json");
        let body = metadata.with_extension("md");
        let original = fs::read_to_string(&body).unwrap();
        let raw = fs::read_to_string(&metadata).unwrap();
        let mut updated: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let target =
            manuscript_target("story-main", "chapter-1", updated["title"].as_str().unwrap());
        updated["title"] = serde_json::json!(edit.title);
        let mut tx = SaveTransaction::begin(&root).unwrap();
        tx.stage(&body, Some(original.clone()), edit.content.clone()).unwrap();
        tx.stage(&metadata, Some(raw), updated.to_string()).unwrap();
        stage_revision(&mut tx, &root, target, "manual", "Interrupted edit", &original).unwrap();
        tx.prepare().unwrap();
        drop(tx);
        fs::write(&body, &edit.content).unwrap();
        if compare {
            let read = read_active_document(&root).unwrap().unwrap();
            assert_eq!(read.content, edit.content);
            assert_eq!(Some(read.title), edit.title);
        }
        let saved = edit_manuscript_text_checked(edit.clone(), Some(guard.clone())).unwrap();
        assert_eq!(Some(saved.active_document.title), edit.title);
        assert!(!root.join("revisions/.pending-editor-save").exists());
        let history = root.join("revisions/manifest.jsonl");
        assert_eq!(fs::read_to_string(&history).unwrap().lines().count(), 1);
        let mut other = edit.clone();
        other.content.push('!');
        assert!(edit_manuscript_text_checked(other, Some(guard.clone()))
            .unwrap_err()
            .contains("save_conflict"));
        updated["external"] = serde_json::json!(true);
        fs::write(metadata, updated.to_string()).unwrap();
        assert!(edit_manuscript_text_checked(edit, Some(guard))
            .unwrap_err()
            .contains("save_conflict"));
        assert_eq!(fs::read_to_string(history).unwrap().lines().count(), 1);
    }
}

/// Neither a reused path nor a clone with a different physical root can authorize replay.
#[test]
fn reviewed_identity_is_checked_before_recovery_and_publication() {
    let temp = tempfile::tempdir().unwrap();
    let root = PathBuf::from(create_project(temp.path(), "Identity").unwrap().path);
    let (edit, guard) = request(&root);
    let mut wrong_root = guard.clone();
    wrong_root.expected_root = Some(temp.path().to_string_lossy().into_owned());
    let mut missing_id = guard.clone();
    missing_id.expected_project_id = None;
    for invalid in [wrong_root, missing_id] {
        assert!(edit_manuscript_text_checked(edit.clone(), Some(invalid))
            .unwrap_err()
            .contains("save_conflict"));
    }
    let body = root.join("stories/story-main/manuscript/chapter-1.md");
    let original = fs::read_to_string(&body).unwrap();
    let mut tx = SaveTransaction::begin(&root).unwrap();
    tx.stage(&body, Some(original.clone()), edit.content.clone()).unwrap();
    tx.prepare().unwrap();
    let journal = tx.journal();
    let mut manifest = read_manifest(&root).unwrap();
    manifest.id = Uuid::new_v4().to_string();
    write_manifest(&root, &manifest).unwrap();
    assert!(tx.commit().unwrap_err().contains("save_conflict"));
    assert!(edit_manuscript_text_checked(edit, Some(guard)).unwrap_err().contains("save_conflict"));
    assert!(SaveTransaction::begin(&root).is_err());
    assert!(journal.exists());
    assert_eq!(fs::read_to_string(body).unwrap(), original);
}

/// Corruption need not break JSON syntax. Detect an altered after-image before touching any file.
#[test]
fn valid_json_with_altered_pending_bytes_is_preserved_for_recovery() {
    let temp = tempfile::tempdir().unwrap();
    let root = PathBuf::from(create_project(temp.path(), "Damaged").unwrap().path);
    let body = root.join("stories/story-main/manuscript/chapter-1.md");
    let original = fs::read_to_string(&body).unwrap();
    let mut tx = SaveTransaction::begin(&root).unwrap();
    tx.stage(&body, Some(original.clone()), "written".into()).unwrap();
    tx.prepare().unwrap();
    let journal = tx.journal();
    drop(tx);
    let altered = fs::read_to_string(&journal).unwrap().replace("written", "damaged");
    fs::write(&journal, &altered).unwrap();
    assert!(read_active_document(&root).is_err());
    assert_eq!(fs::read_to_string(&journal).unwrap(), altered);
    assert_eq!(fs::read_to_string(&body).unwrap(), original);
}

/// Simulate an outside edit during temp-file sync. The validation hook must run with the
/// completed temp still present and abort before any rename can overwrite that edit.
#[test]
fn publication_checks_the_destination_after_flushing_the_temp() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("chapter.md");
    fs::write(&file, "old").unwrap();
    let result = publish_guarded(&file, b"new", false, || {
        assert!(fs::read_dir(temp.path()).unwrap().flatten().any(|item| item
            .path()
            .extension()
            .is_some_and(|ext| ext == "tmp")
            && fs::read(item.path()).unwrap() == b"new"));
        fs::write(&file, "outside").unwrap();
        Err(conflict())
    });
    assert!(result.unwrap_err().starts_with("save_conflict:"));
    assert_eq!(fs::read_to_string(&file).unwrap(), "outside");
    assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
}
