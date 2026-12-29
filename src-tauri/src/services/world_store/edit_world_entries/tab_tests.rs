//! Real project files exercise guarded editor writes, single-entry reads and citation review.
use super::*;
use crate::services::world_store::memory_tests::fixture;
use std::fs;

/// Capture the UUID and resolved directory as a freshly opened editor would.
fn binding(root: &Path) -> SaveGuard {
    SaveGuard {
        expected_project_id: Some(read_manifest(root).unwrap().id),
        expected_root: Some(root.canonicalize().unwrap().to_string_lossy().into_owned()),
        ..Default::default()
    }
}

/// A malformed unrelated descriptor must not block reading or acknowledging this entry.
#[test]
fn notes_retain_opaque_sidecars_and_pin_updates_only_its_own_field() {
    let (_tmp, request, id) = fixture();
    let root = Path::new(&request.project_path);
    let mut guard = binding(root);
    let mut meta: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(entry_path(root, &id)).unwrap()).unwrap();
    meta["future"] = serde_json::json!({"x":23});
    let raw = format!("  {meta}\r\n");
    fs::write(entry_path(root, &id), &raw).unwrap();
    let fact = serde_json::json!({"id":"candidate","entry_id":id,"predicate":"name","value":"Nara","source":"Notes","status":"proposed","confidence":1.0,"future":[1,2]});
    let facts = format!(" \r\n {fact} \r\n");
    fs::write(facts_path(root, &id), &facts).unwrap();
    fs::write(root.join("stories/story-main/story.json"), "{").unwrap();
    let read =
        ReadWorldEntryRequest { project_path: request.project_path.clone(), entry_id: id.clone() };
    let before = read_world_tab(read.clone(), &guard, None).unwrap();
    guard.expected_disk_version = Some(before.disk_version);
    let mut input = SaveWorldNotesRequest {
        project_path: request.project_path.clone(),
        entry_id: id.clone(),
        name: before.entry.name,
        notes: "Old stone\r\n🪨\n".into(),
    };
    let after = save_world_notes(input.clone(), &guard).unwrap();
    assert_eq!(after.fact_count, 1);
    assert_eq!(fs::read_to_string(entry_path(root, &id)).unwrap(), raw);
    assert_eq!(fs::read_to_string(facts_path(root, &id)).unwrap(), facts);
    // An ordinary completed write has no replay receipt. Equal bytes alone prove nothing.
    assert!(save_world_notes(input.clone(), &guard).unwrap_err().contains("save_conflict"));
    assert_eq!(after, read_world_tab(read, &binding(root), None).unwrap());
    input.notes.push('!');
    assert!(save_world_notes(input, &guard).unwrap_err().contains("save_conflict"));
    assert!(pin(root, &id, true, &guard).is_err());
    guard.expected_disk_version = Some(after.disk_version);
    let pinned = pin(root, &id, true, &guard).unwrap();
    assert!(pinned.entry.pinned);
    assert_eq!(pinned.notes, after.notes);
    assert_eq!(pinned.facts_version, after.facts_version);
    assert_ne!(pinned.metadata_version, after.metadata_version);
    assert_eq!(fs::read_to_string(facts_path(root, &id)).unwrap(), facts);
    meta["pinned"] = serde_json::json!(true);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(
            &fs::read_to_string(entry_path(root, &id)).unwrap()
        )
        .unwrap(),
        meta
    );
}

/// Guards must reject a replacement project and a moved folder, even with identical file data.
#[test]
fn missing_fact_file_stays_absent_and_owner_replacements_cannot_write() {
    let (_tmp, request, id) = fixture();
    let root = Path::new(&request.project_path);
    let facts = facts_path(root, &id);
    if facts.exists() {
        fs::remove_file(&facts).unwrap();
    }
    let mut guard = binding(root);
    let before = snapshot(root, &id).unwrap();
    guard.expected_disk_version = Some(before.version.clone());
    let mut wrong = guard.clone();
    wrong.expected_project_id = Some("another".into());
    assert!(pin(root, &id, true, &wrong).is_err());
    wrong = guard.clone();
    wrong.expected_root = Some(root.parent().unwrap().to_string_lossy().into_owned());
    assert!(pin(root, &id, true, &wrong).is_err());
    assert_eq!(snapshot(root, &id).unwrap().version, before.version);
    assert!(pin(root, &id, true, &guard).unwrap().entry.pinned);
    assert!(!facts.exists());
}

/// Simulate a crash at journal publication. A read may finish recovery before Retry.
#[test]
fn only_the_exact_replayed_notes_can_be_acknowledged_with_an_old_guard() {
    let (_tmp, request, id) = fixture();
    let root = Path::new(&request.project_path);
    let mut guard = binding(root);
    let before = snapshot(root, &id).unwrap();
    guard.expected_disk_version = Some(before.version.clone());
    let mut input = SaveWorldNotesRequest {
        project_path: request.project_path.clone(),
        entry_id: id.clone(),
        name: before.entry.name,
        notes: "Replayed notes".into(),
    };
    {
        let mut tx = SaveTransaction::begin(root).unwrap();
        tx.stage(&entry_path(root, &id), Some(before.metadata.clone()), before.metadata).unwrap();
        tx.stage(
            &entry_path(root, &id).with_extension("md"),
            Some(before.notes),
            input.notes.clone(),
        )
        .unwrap();
        if let Some(raw) = before.raw_facts {
            tx.stage(&facts_path(root, &id), Some(raw.clone()), raw).unwrap();
        }
        tx.prepare().unwrap();
    }
    let read = ReadWorldEntryRequest { project_path: request.project_path.clone(), entry_id: id };
    let recovered = read_world_tab(read, &binding(root), None).unwrap();
    assert_eq!(recovered, save_world_notes(input.clone(), &guard).unwrap());
    input.notes.push('!');
    assert!(save_world_notes(input, &guard).unwrap_err().contains("save_conflict"));
}

/// Merging notes requires all reviewed quotations to agree with both disk and open sources.
#[test]
fn merge_rechecks_provenance_in_saved_and_open_chapters() {
    use crate::models::story_memory::{make_anchor, SourceKey};
    use crate::services::project_store::project_lifecycle::save_document;
    let (_tmp, request, id) = fixture();
    let root = Path::new(&request.project_path);
    let mut guard = binding(root);
    save_document(&request.project_path, "story-main", "chapter-1", "Quay").unwrap();
    let anchor = make_anchor(
        SourceKey {
            project_id: guard.expected_project_id.clone().unwrap(),
            kind: "manuscript".into(),
            story_id: Some("story-main".into()),
            document_id: "chapter-1".into(),
        },
        "body",
        "Opening",
        None,
        "Quay",
        0,
        4,
    )
    .unwrap();
    let fact = serde_json::json!({"id":"f","entry_id":id,"predicate":"home","value":"Quay","source":"Chapter","status":"accepted","confidence":1.0,"provenance":anchor});
    fs::write(facts_path(root, &id), fact.to_string()).unwrap();
    let read = ReadWorldEntryRequest { project_path: request.project_path.clone(), entry_id: id };
    let initial = read_world_tab(read.clone(), &guard, Some(&[])).unwrap();
    guard.expected_disk_version = Some(initial.disk_version);
    assert_eq!(initial.citation_count, 1);
    let changed = SearchLoadedDocument {
        story_id: "story-main".into(),
        document_id: "chapter-1".into(),
        title: "Opening".into(),
        content: "Pier".into(),
        target_type: None,
    };
    assert!(read_world_tab(read.clone(), &guard, Some(&[changed]))
        .unwrap_err()
        .contains("quotation"));
    save_document(&request.project_path, "story-main", "chapter-1", "Pier").unwrap();
    assert!(read_world_tab(read.clone(), &guard, Some(&[])).unwrap_err().contains("quotation"));
    assert!(read_world_tab(read, &guard, None).is_ok());
}

/// Preview is a decision about exact historical bytes, including older snapshots without a seal.
#[test]
fn desktop_restore_checks_legacy_bytes_owner_and_pending_save_before_writing() {
    use crate::cmd::revisions::{preview_revision_checked, restore_revision_checked};
    use crate::models::revision::{PreviewRevisionRequest, RestoreRevisionRequest, RevisionOwner};
    let (_tmp, request, id) = fixture();
    let root = Path::new(&request.project_path);
    let before = snapshot(root, &id).unwrap();
    let owner = RevisionOwner {
        project_id: before.entry.project_id.clone(),
        resolved_root: root.canonicalize().unwrap().to_string_lossy().into_owned(),
    };
    let legacy = serde_json::json!({"id":"old","target_type":"world_entry","target_id":id,"entry_id":id,
        "title":"Nara","source":"manual","summary":"Earlier","snapshot_path":"revisions/patches/legacy.md",
        "word_count":1,"created_at":"2020-01-01T00:00:00Z"});
    let history = root.join("revisions/manifest.jsonl");
    let index = format!("{legacy}\n");
    fs::write(&history, &index).unwrap();
    let file = root.join("revisions/patches/legacy.md");
    fs::write(&file, "Reviewed").unwrap();
    let preview = || {
        preview_revision_checked(
            PreviewRevisionRequest {
                project_path: request.project_path.clone(),
                revision_id: "old".into(),
            },
            owner.clone(),
        )
        .unwrap()
    };
    let token = preview().preview_token;
    let restore = |token: String, owner: RevisionOwner| {
        restore_revision_checked(
            RestoreRevisionRequest {
                project_path: request.project_path.clone(),
                revision_id: "old".into(),
                expected_current_content: Some(before.notes.clone()),
            },
            before.version.clone(),
            token,
            owner,
        )
    };
    fs::write(&file, "Changed").unwrap();
    assert!(restore(token, owner.clone()).is_err());
    let fresh = preview().preview_token;
    let mut wrong = owner.clone();
    wrong.project_id = "other".into();
    assert!(restore(fresh.clone(), wrong).is_err());
    let mut wrong = owner.clone();
    wrong.resolved_root = root.parent().unwrap().to_string_lossy().into_owned();
    assert!(restore(fresh.clone(), wrong).is_err());
    let pending = root.join("revisions/.pending-editor-save");
    fs::write(&pending, "pending").unwrap();
    assert!(restore(fresh.clone(), owner.clone()).is_err());
    assert_eq!(fs::read_to_string(&pending).unwrap(), "pending");
    fs::remove_file(pending).unwrap();
    assert_eq!(snapshot(root, &id).unwrap().version, before.version);
    assert_eq!(fs::read_to_string(history).unwrap(), index);
    assert_eq!(
        restore(fresh, owner.clone()).unwrap().restored_world_entry.unwrap().notes,
        "Changed"
    );
}

/// Reversing a restore must distinguish an absent file from an existing, empty one.
#[test]
fn restoring_missing_facts_removes_only_the_reviewed_sidecar_and_undo_restores_it() {
    use crate::models::revision::{PreviewRevisionRequest, RestoreRevisionRequest, RevisionOwner};
    use crate::services::revisions::revision_history::{preview_revision, restore_reviewed_world};
    let (_tmp, request, id) = fixture();
    let root = Path::new(&request.project_path);
    let facts = facts_path(root, &id);
    if facts.exists() {
        fs::remove_file(&facts).unwrap();
    }
    let first = snapshot(root, &id).unwrap();
    let owner = RevisionOwner {
        project_id: first.entry.project_id,
        resolved_root: root.canonicalize().unwrap().to_string_lossy().into_owned(),
    };
    let mut tx = SaveTransaction::begin(root).unwrap();
    let old = stage_world_revision(
        &mut tx,
        root,
        world_entry_target(&id, "Nara"),
        "manual",
        "Earlier",
        "Before",
        WorldRevisionSnapshot { metadata: first.metadata, raw_facts: None },
    )
    .unwrap();
    tx.commit().unwrap();
    fs::write(&facts, " \r\n").unwrap();
    let restore = |revision_id: String| {
        let current = snapshot(root, &id).unwrap();
        let reviewed = preview_revision(PreviewRevisionRequest {
            project_path: request.project_path.clone(),
            revision_id: revision_id.clone(),
        })
        .unwrap();
        restore_reviewed_world(
            RestoreRevisionRequest {
                project_path: request.project_path.clone(),
                revision_id,
                expected_current_content: Some(current.notes),
            },
            &current.version,
            &reviewed.preview_token,
            &owner,
        )
        .unwrap()
    };
    let restored = restore(old.id);
    assert!(!facts.exists());
    assert_eq!(
        snapshot(root, &id).unwrap().version,
        restored.restored_world_entry.unwrap().disk_version
    );
    restore(restored.created_revision.unwrap().id);
    assert_eq!(fs::read_to_string(facts).unwrap(), " \r\n");
}
