//! Simulate loss of the process at each publication boundary without sharing faults across tests.
use super::*;
use crate::services::{
    document_store::delete_documents::delete_document,
    project_store::project_lifecycle::{create_project, open_project, save_document},
};
use std::{cell::Cell, panic::catch_unwind};

thread_local! { static STOP_AFTER: Cell<usize> = const {Cell::new(0)}; }

/// Panic only after the selected durable change. Unwinding releases the process lock.
pub(super) fn boundary() {
    STOP_AFTER.with(|remaining| {
        if remaining.get() > 0 {
            remaining.set(remaining.get() - 1);
            assert_ne!(remaining.get(), 0, "injected process interruption");
        }
    });
}

/// Comparing bytes also detects accidental reserialization of saved text or session metadata.
fn chapter_bytes(root: &Path) -> Vec<Vec<u8>> {
    ["md", "json"]
        .map(|ext| {
            fs::read(root.join(format!("stories/story-main/manuscript/chapter-1.{ext}"))).unwrap()
        })
        .to_vec()
}

/// Every fixture has an active tab so both the manifest and session change during deletion.
fn fixture() -> (tempfile::TempDir, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let root = PathBuf::from(create_project(folder.path(), "Restart").unwrap().path);
    save_document(&root, "story-main", "chapter-1", "Last saved 🐈\r\n").unwrap();
    fs::write(root.join(SESSION),r#"{"tabs_initialized":true,"active_tab_id":"story-main:chapter-1","open_tabs":[{"story_id":"story-main","document_id":"chapter-1"}]}"#).unwrap();
    (folder, root)
}

/// Use real deletion so the test covers the same journal and fallback choices as the UI.
fn remove(root: &Path) {
    delete_document(serde_json::from_value(serde_json::json!({"project_path":root,"story_id":"story-main","document_id":"chapter-1"})).unwrap()).unwrap();
}

/// Interruption after the journal, either source removal, or any of three control writes rolls back.
#[test]
fn incomplete_delete_reopens_the_previous_workspace() {
    for step in 1..=6 {
        let (_folder, root) = fixture();
        let session = fs::read(root.join(SESSION)).unwrap();
        let manifest = fs::read(root.join(MANIFEST)).unwrap();
        let chapter = chapter_bytes(&root);
        STOP_AFTER.set(step);
        assert!(catch_unwind(|| remove(&root)).is_err(), "delete boundary {step}");
        assert!(root.join(PENDING).exists());
        for _ in 0..2 {
            open_project(&root).unwrap();
            assert_eq!(chapter_bytes(&root), chapter);
            assert_eq!(fs::read(root.join(SESSION)).unwrap(), session);
            assert_eq!(fs::read(root.join(MANIFEST)).unwrap(), manifest);
            assert!(list(&root).unwrap().is_empty());
            ensure_settled(&root).unwrap();
        }
    }
}

/// A confirmed restore interrupted after any file publication completes exactly once on reopen.
#[test]
fn incomplete_restore_finishes_on_reopen() {
    for step in 1..=4 {
        let (_folder, root) = fixture();
        let chapter = chapter_bytes(&root);
        remove(&root);
        let id = list(&root).unwrap().remove(0).id;
        let files = backup_files(&root).unwrap();
        assert_eq!(files.len(), 3);
        STOP_AFTER.set(step);
        assert!(catch_unwind(|| restore(&root, &id)).is_err(), "restore boundary {step}");
        assert!(root.join(PENDING).exists());
        assert!(backup_files(&root).is_err());
        for _ in 0..2 {
            open_project(&root).unwrap();
            assert_eq!(chapter_bytes(&root), chapter);
            assert!(list(&root).unwrap().is_empty());
            assert_eq!(backup_files(&root).unwrap(), files);
            ensure_settled(&root).unwrap();
        }
    }
}

/// A different live file appearing after the crash must never be replaced, even on restart.
#[test]
fn recovery_reports_the_colliding_file_and_can_retry() {
    let (_folder, root) = fixture();
    let original = chapter_bytes(&root);
    remove(&root);
    let id = list(&root).unwrap().remove(0).id;
    STOP_AFTER.set(2);
    assert!(catch_unwind(|| restore(&root, &id)).is_err());
    let metadata = root.join("stories/story-main/manuscript/chapter-1.json");
    fs::write(&metadata, "independent edit").unwrap();
    let error = open_project(&root).unwrap_err();
    assert!(error.contains("chapter-1.json"));
    assert_eq!(fs::read_to_string(&metadata).unwrap(), "independent edit");
    assert!(root.join(PENDING).exists());
    fs::rename(&metadata, root.join("independent-copy.json")).unwrap();
    open_project(&root).unwrap();
    assert_eq!(chapter_bytes(&root), original);
    ensure_settled(&root).unwrap();
}
