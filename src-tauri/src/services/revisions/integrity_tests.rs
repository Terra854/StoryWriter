//! Disposable offline projects verify exact snapshots, damaged index repair and save limits.
use super::revision_history::*;
use crate::models::revision::*;
use crate::services::project_store::project_lifecycle as projects;
use std::{fs, path::Path};

/// The starter manuscript is the only target in these disposable projects.
fn history(root: &Path) -> ListRevisionsResponse {
    list_revisions(ListRevisionsRequest {
        project_path: root.to_string_lossy().into_owned(),
        target_type: "manuscript".into(),
        story_id: Some("story-main".into()),
        document_id: Some("chapter-1".into()),
        entry_id: None,
    })
    .unwrap()
}

/// Keep a known good version on both sides of malformed bytes. Repair must preserve every byte.
#[test]
fn broken_rows_do_not_hide_valid_history_or_allow_stale_repair() {
    let tmp = tempfile::tempdir().unwrap();
    let p = projects::create_project(tmp.path(), "History").unwrap();
    let root = Path::new(&p.path);
    for text in ["One", "Two"] {
        projects::save_document(root, "story-main", "chapter-1", text).unwrap();
    }
    let path = root.join("revisions/manifest.jsonl");
    let original = fs::read(&path).unwrap();
    let mut broken = original.clone();
    let split = broken.iter().position(|b| *b == b'\n').unwrap() + 1;
    broken.splice(split..split, b"{\"partial\":\n".iter().copied());
    fs::write(&path, &broken).unwrap();
    let first = history(root);
    assert_eq!(first.revisions.len(), 2);
    assert_eq!(first.damaged_lines, [2]);
    broken.extend_from_slice(b"\xfe\n");
    fs::write(&path, &broken).unwrap();
    assert!(repair_revision_history(root, &first.manifest_version).is_err());
    let current = history(root);
    assert_eq!(current.damaged_lines, [2, 4]);
    let archive = repair_revision_history(root, &current.manifest_version).unwrap();
    assert_eq!(fs::read(root.join(archive)).unwrap(), broken);
    assert_eq!(fs::read(&path).unwrap(), original);
    assert!(history(root).damaged_lines.is_empty());
}

/// A malformed JSON line must stay archived even when a subsequent save appends another good record.
#[test]
fn repair_archives_the_complete_utf8_index_and_leaves_legacy_history_unverified() {
    let tmp = tempfile::tempdir().unwrap();
    let p = projects::create_project(tmp.path(), "Recovery").unwrap();
    let root = Path::new(&p.path);
    projects::save_document(root, "story-main", "chapter-1", "Original").unwrap();
    let path = root.join("revisions/manifest.jsonl");
    let mut legacy: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    legacy["id"] = serde_json::json!("rev_legacy");
    legacy.as_object_mut().unwrap().remove("integrity");
    legacy["legacy_note"] = serde_json::json!("Reference only");
    fs::write(&path, format!("{legacy}\n{{partial")).unwrap();
    projects::save_document(root, "story-main", "chapter-1", "After").unwrap();
    let damaged = fs::read(&path).unwrap();
    let records = history(root);
    assert_eq!(records.revisions.len(), 2);
    assert_eq!(records.damaged_lines, [2]);
    let archive = repair_revision_history(root, &records.manifest_version).unwrap();
    assert_eq!(fs::read(root.join(archive)).unwrap(), damaged);
    assert!(fs::read_to_string(&path).unwrap().contains("Reference only"));
    let preview = preview_revision(PreviewRevisionRequest {
        project_path: p.path,
        revision_id: "rev_legacy".into(),
    })
    .unwrap();
    assert!(preview.revision.integrity.is_none());
}

/// Automatic world milestones obey the same interval while preserving manual changes separately.
#[test]
fn world_and_manuscript_autosaves_use_independent_milestones() {
    use crate::models::{
        world_store_create_world_categories::CreateWorldCategoryRequest,
        world_store_create_world_entries::CreateWorldEntryRequest,
        world_store_edit_world_entries::{ReadWorldEntryRequest, UpdateWorldEntryRequest},
    };
    use crate::services::world_store::{
        create_world_categories::create_world_category,
        create_world_entries::create_world_entry,
        edit_world_entries::{read_world_entry, update_world_entry_with_revision},
    };
    let tmp = tempfile::tempdir().unwrap();
    let path = projects::create_project(tmp.path(), "Timed notes").unwrap().path;
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: path.clone(),
        name: "People".into(),
        plural_name: None,
        icon_key: "user".into(),
        accent_color: "#d8a76f".into(),
    })
    .unwrap()
    .category;
    let id = create_world_entry(CreateWorldEntryRequest {
        project_path: path.clone(),
        category_id: category.id.clone(),
        name: "Vex".into(),
        status: "draft".into(),
        summary: String::new(),
    })
    .unwrap()
    .entry
    .id;
    let mut current = read_world_entry(ReadWorldEntryRequest {
        project_path: path.clone(),
        entry_id: id.clone(),
    })
    .unwrap();
    projects::save_versioned_document(
        &path,
        "story-main",
        "chapter-1",
        "Opening",
        None,
        "autosave",
        "Automatic",
        None,
    )
    .unwrap();
    for (n, source) in ["autosave", "autosave", "manual", "autosave"].into_iter().enumerate() {
        let save = UpdateWorldEntryRequest {
            project_path: path.clone(),
            entry_id: id.clone(),
            category_id: category.id.clone(),
            name: "Vex".into(),
            aliases: vec![],
            status: "draft".into(),
            summary: String::new(),
            notes: format!("Notes {n}"),
            facts: vec![],
        };
        current =
            update_world_entry_with_revision(save, source, "Notes", Some(&current.disk_version))
                .unwrap();
    }
    let rows = list_revisions(ListRevisionsRequest {
        project_path: path.clone(),
        target_type: "world_entry".into(),
        entry_id: Some(id),
        document_id: None,
        story_id: None,
    })
    .unwrap()
    .revisions;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].source, "manual");
    assert_eq!(rows[1].source, "autosave");
    assert_eq!(history(Path::new(&path)).revisions.len(), 1);
}

/// Changing one byte or the owner is a failed verification, never reviewable prose.
#[test]
fn preview_and_restore_recheck_integrity_and_exact_preconditions() {
    let tmp = tempfile::tempdir().unwrap();
    let p = projects::create_project(tmp.path(), "Exact").unwrap();
    let root = Path::new(&p.path);
    let first = projects::save_document(root, "story-main", "chapter-1", "Word").unwrap();
    let current = projects::save_document(root, "story-main", "chapter-1", "Next ").unwrap();
    let rev = history(root).revisions.remove(0);
    let preview = PreviewRevisionRequest { project_path: p.path.clone(), revision_id: rev.id };
    let restore = RestoreRevisionRequest {
        project_path: p.path.clone(),
        revision_id: preview.revision_id.clone(),
        expected_current_content: Some("Next ".into()),
    };
    assert!(restore_revision_checked(restore.clone(), first.disk_version.as_deref())
        .unwrap_err()
        .contains("save_conflict"));
    assert!(restore_revision_checked(
        RestoreRevisionRequest { expected_current_content: Some("Next".into()), ..restore.clone() },
        current.disk_version.as_deref()
    )
    .unwrap_err()
    .contains("unsaved"));
    assert!(preview_revision(preview.clone()).unwrap().revision.integrity.is_some());
    fs::write(root.join(rev.snapshot_path), "Worm").unwrap();
    assert!(preview_revision(preview).unwrap_err().contains("integrity"));
    assert!(restore_revision_checked(restore, current.disk_version.as_deref())
        .unwrap_err()
        .contains("integrity"));
    assert_eq!(projects::read_document(root, "story-main", "chapter-1").unwrap(), current);
}

/// Chapter restore is an inline editor action. No direct renderer call can bypass review
/// even when the original and replacement project have identical chapters.
#[test]
fn desktop_history_refuses_direct_chapter_writes_and_replacement_owners() {
    use crate::cmd::revisions::{preview_revision_checked, restore_revision_checked};
    use crate::services::project_store::manifest_repository::{read_manifest, write_manifest};
    let tmp = tempfile::tempdir().unwrap();
    let p = projects::create_project(tmp.path(), "Original").unwrap();
    let root = Path::new(&p.path);
    let current = projects::save_document(root, "story-main", "chapter-1", "Current").unwrap();
    let rev = history(root).revisions.remove(0);
    let mut manifest = read_manifest(root).unwrap();
    let owner = RevisionOwner {
        project_id: manifest.id.clone(),
        resolved_root: root.canonicalize().unwrap().to_string_lossy().into_owned(),
    };
    let preview = PreviewRevisionRequest { project_path: p.path.clone(), revision_id: rev.id };
    let reviewed = preview_revision_checked(preview.clone(), owner.clone()).unwrap();
    let attempt = || {
        restore_revision_checked(
            RestoreRevisionRequest {
                project_path: p.path.clone(),
                revision_id: preview.revision_id.clone(),
                expected_current_content: Some(current.content.clone()),
            },
            current.disk_version.clone().unwrap(),
            reviewed.preview_token.clone(),
            owner.clone(),
        )
    };
    assert!(attempt().unwrap_err().contains("inline review"));
    manifest.id = "different-project".into();
    write_manifest(root, &manifest).unwrap();
    assert!(attempt().unwrap_err().contains("save_conflict"));
    assert!(preview_revision_checked(preview.clone(), owner.clone()).is_err());
    assert_eq!(history(root).revisions.len(), 1);
    assert_eq!(projects::read_document(root, "story-main", "chapter-1").unwrap(), current);
}

/// The interval applies per qualified target. Author-selected milestones must always be retained.
#[test]
fn frequent_automatic_saves_keep_manual_and_reviewed_milestones() {
    let tmp = tempfile::tempdir().unwrap();
    let p = projects::create_project(tmp.path(), "Bounded").unwrap();
    let root = Path::new(&p.path);
    let mut current = projects::read_document(root, "story-main", "chapter-1").unwrap();
    let body = "a".repeat(65536);
    for n in 0..40 {
        current = projects::save_versioned_document(
            root,
            "story-main",
            "chapter-1",
            &format!("{body}{n}"),
            None,
            "autosave",
            "Automatic save",
            current.disk_version.as_deref(),
        )
        .unwrap();
    }
    assert!(current.content.ends_with("39"));
    let set = history(root);
    assert!((1..=2).contains(&set.revisions.len()));
    assert!(set.revisions.iter().all(|r| r.source == "autosave"));
    for source in ["manual", "ai_assisted", "restored"] {
        current = projects::save_versioned_document(
            root,
            "story-main",
            "chapter-1",
            source,
            None,
            source,
            source,
            current.disk_version.as_deref(),
        )
        .unwrap();
    }
    let after = history(root);
    assert_eq!(after.revisions.len(), set.revisions.len() + 3);
    assert_eq!(after.revisions[0].source, "restored");
    assert_eq!(after.revisions[1].source, "ai_assisted");
    assert_eq!(after.revisions[2].source, "manual");
}

/// An old renderer cannot overwrite external edits by omitting the reviewed disk version.
#[test]
fn exposed_writers_require_guarded_versions() {
    use crate::cmd::{
        document_store_edit_manuscript_text::edit_manuscript_text_checked,
        document_store_save_and_save_all::save_all_documents_checked,
        project::save_project_document_checked,
        world_store_edit_world_entries::update_world_entry_checked,
    };
    use crate::models::{
        document_store_edit_manuscript_text::EditManuscriptTextRequest,
        document_store_save_and_save_all::SaveAllDocumentsRequest,
        world_store_edit_world_entries::UpdateWorldEntryRequest,
    };
    let tmp = tempfile::tempdir().unwrap();
    let p = projects::create_project(tmp.path(), "Guarded").unwrap();
    let read = || projects::read_document(&p.path, "story-main", "chapter-1").unwrap();
    let opened = read();
    let row = serde_json::json!({"project_path":p.path,"story_id":"story-main","document_id":"chapter-1","content":"old"});
    let edit: EditManuscriptTextRequest = serde_json::from_value(row.clone()).unwrap();
    let all: SaveAllDocumentsRequest =
        serde_json::from_value(serde_json::json!({"project_path":p.path,"documents":[row]}))
            .unwrap();
    let world:UpdateWorldEntryRequest=serde_json::from_value(serde_json::json!({"project_path":p.path,"entry_id":"entry","category_id":"category","name":"Any","aliases":[],"status":"draft","summary":"","notes":"old","facts":[]})).unwrap();
    assert!(edit_manuscript_text_checked(edit, None).unwrap_err().contains("save_conflict"));
    assert!(save_all_documents_checked(all, None).unwrap_err().contains("save_conflict"));
    assert!(update_world_entry_checked(world, None).unwrap_err().contains("save_conflict"));
    assert!(save_project_document_checked(
        p.path.clone(),
        "story-main".into(),
        "chapter-1".into(),
        "old".into(),
        None
    )
    .unwrap_err()
    .contains("save_conflict"));
    assert_eq!(read(), opened);
}

/// A divergent pending save remains available for inspection instead of being replayed on the copy.
#[test]
fn rescue_keeps_original_and_journal_and_opens_a_separate_copy() {
    use crate::services::project_store::atomic_write::SaveTransaction;
    let tmp = tempfile::tempdir().unwrap();
    let p = projects::create_project(tmp.path(), "Interrupted").unwrap();
    let root = Path::new(&p.path);
    let relative = "stories/story-main/manuscript/chapter-1.md";
    let path = root.join(relative);
    let mut tx = SaveTransaction::begin(root).unwrap();
    tx.stage(&path, Some(fs::read_to_string(&path).unwrap()), "Pending".into()).unwrap();
    tx.prepare().unwrap();
    drop(tx);
    fs::write(&path, "External").unwrap();
    let journal = fs::read(root.join("revisions/.pending-editor-save")).unwrap();
    assert!(projects::open_project(root).is_err());
    assert!(rescue_pending_save(root, root).is_err());
    let rescued = rescue_pending_save(root, tmp.path()).unwrap();
    let copy = Path::new(&rescued);
    assert_eq!(fs::read(root.join("revisions/.pending-editor-save")).unwrap(), journal);
    assert_eq!(fs::read(copy.join(".rescue/.pending-editor-save")).unwrap(), journal);
    assert!(!copy.join("revisions/.pending-editor-save").exists());
    assert_eq!(fs::read_to_string(path).unwrap(), "External");
    projects::open_project(copy).unwrap();
    assert_eq!(fs::read_to_string(copy.join(relative)).unwrap(), "External");
}
