//! Structural edits must never launder stale editor versions or overwrite unclaimed files.
use std::{fs, path::Path};
use storytelling_ai_canvas_lib::{
    models::{
        document_store_chapter_organization::{
            ChapterGuard, RenameChapterRequest, ReorderChaptersRequest,
        },
        document_store_create_chapters::CreateChapterRequest,
        import_export::ImportCleanProjectContentRequest,
    },
    services::{
        document_store::{
            chapter_organization::{rename_checked, reorder_checked},
            create_chapters::create_chapter,
        },
        import_export::project_content::import_clean_project_content,
        project_store::project_lifecycle::{
            create_project, read_document, save_versioned_document,
        },
    },
};

/// Snapshot the metadata/body fingerprint used by ordinary guarded saves.
fn guard(root: &str, id: &str) -> ChapterGuard {
    let doc = read_document(root, "story-main", id).unwrap();
    ChapterGuard {
        story_id: doc.story_id,
        document_id: doc.document_id,
        disk_version: doc.disk_version.unwrap(),
        reviewed: None,
    }
}

/// Use a real second chapter so the first one is inactive during rename and reorder.
fn chapter(root: &str, name: &str) -> CreateChapterRequest {
    CreateChapterRequest {
        project_path: root.into(),
        story_id: Some("story-main".into()),
        title: name.into(),
        kind: "chapter".into(),
        status: "draft".into(),
    }
}

/// An external body edit invalidates both operations before any metadata can be published.
#[test]
fn structural_guards_cover_inactive_and_closed_chapters() {
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Guard").unwrap();
    let root = &project.path;
    let other = create_chapter(chapter(root, "Second")).unwrap().document.id;
    let before = guard(root, "chapter-1");
    let second = guard(root, &other);
    let folder = Path::new(root).join("stories/story-main/manuscript");
    let original = fs::read(folder.join("second.json")).unwrap();
    fs::write(folder.join("chapter-1.md"), "external").unwrap();
    let rename = RenameChapterRequest {
        project_path: root.clone(),
        story_id: "story-main".into(),
        document_id: "chapter-1".into(),
        title: "Renamed".into(),
    };
    assert!(rename_checked(rename.clone(), vec![before.clone()])
        .unwrap_err()
        .contains("save_conflict"));
    let order = ReorderChaptersRequest {
        project_path: root.clone(),
        story_id: "story-main".into(),
        ordered_document_ids: vec![other.clone(), "chapter-1".into()],
    };
    assert!(reorder_checked(order.clone(), vec![second.clone(), before])
        .unwrap_err()
        .contains("save_conflict"));
    assert_eq!(fs::read(folder.join("second.json")).unwrap(), original);
    assert!(reorder_checked(order.clone(), vec![second.clone()]).is_err());
    let fresh = guard(root, "chapter-1");
    let renamed = rename_checked(rename, vec![fresh.clone()]).unwrap();
    assert_eq!(renamed.versions[0].previous, fresh.disk_version);
    assert_eq!(renamed.versions[0].disk_version, guard(root, "chapter-1").disk_version);
    let changed = reorder_checked(order, vec![second, guard(root, "chapter-1")]).unwrap();
    assert_eq!(changed.versions.len(), 2);
    for v in &changed.versions {
        assert_eq!(v.disk_version, guard(root, &v.document_id).disk_version);
    }
    assert_eq!(fs::read_to_string(folder.join("chapter-1.md")).unwrap(), "external");
    // Save an outstanding draft against the acknowledged reorder, without reloading any body.
    let saved = save_versioned_document(
        root,
        "story-main",
        "chapter-1",
        "continued typing",
        None,
        "manual",
        "Saved draft",
        Some(&changed.versions[1].disk_version),
    )
    .unwrap();
    assert_eq!(saved.title, "Renamed");
    assert_eq!(saved.content, "continued typing");
}

/// Orphaned notes, facts and prose are not free names. Imports publish the supplied body in one transaction.
#[test]
fn imports_and_creation_skip_any_existing_sidecar() {
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Collision").unwrap();
    let root = Path::new(&project.path);
    let folder = root.join("stories/story-main/manuscript");
    fs::write(folder.join("orphan.md"), "keep prose").unwrap();
    let created = create_chapter(chapter(&project.path, "Orphan")).unwrap();
    assert_eq!(created.document.id, "orphan-2");
    assert_eq!(fs::read_to_string(folder.join("orphan.md")).unwrap(), "keep prose");
    let source = temp.path().join("Harbor.md");
    fs::write(&source, "# Harbor\n\nKeep this import.").unwrap();
    let world = root.join("world/entries");
    fs::create_dir_all(&world).unwrap();
    for suffix in ["entry_harbor.md", "entry_harbor_2.facts.jsonl", "entry_harbor_3.json"] {
        fs::write(world.join(suffix), "keep sidecar").unwrap();
    }
    for mode in ["world_entry", "manuscript"] {
        let result = import_clean_project_content(ImportCleanProjectContentRequest {
            project_path: project.path.clone(),
            source_paths: vec![source.to_string_lossy().into_owned()],
            import_as: mode.into(),
            target_story_id: None,
            world_category_id: None,
        })
        .unwrap();
        assert_eq!(result.imported_items.len(), 1, "{:?}", result.skipped);
        let id = &result.imported_items[0].item_id;
        let body = if mode == "world_entry" {
            assert_eq!(id, "entry_harbor_4");
            world.join(format!("{id}.md"))
        } else {
            folder.join(format!("{id}.md"))
        };
        assert!(fs::read_to_string(body).unwrap().contains("Keep this import."));
    }
    for suffix in ["entry_harbor.md", "entry_harbor_2.facts.jsonl", "entry_harbor_3.json"] {
        assert_eq!(fs::read_to_string(world.join(suffix)).unwrap(), "keep sidecar");
    }
}

/// A fresh disk read for a closed chapter does not authorize changes to a stale tree row.
#[test]
fn closed_guard_checks_the_displayed_row_and_preserves_extensions() {
    use storytelling_ai_canvas_lib::services::project_store::project_lifecycle::read_workspace;
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Closed").unwrap();
    let root = &project.path;
    let original = read_workspace(root).unwrap().documents.remove(0);
    let path = Path::new(root).join(&original.metadata_path);
    let mut metadata = serde_json::to_value(&original).unwrap();
    metadata["title"] = serde_json::json!("Edited externally");
    metadata["extension"] = serde_json::json!({"owner":"local"});
    fs::write(&path, metadata.to_string()).unwrap();
    let request = RenameChapterRequest {
        project_path: root.clone(),
        story_id: original.story_id.clone(),
        document_id: original.id.clone(),
        title: "Reviewed".into(),
    };
    let mut baseline = guard(root, &original.id);
    baseline.reviewed = Some(original);
    assert!(rename_checked(request.clone(), vec![baseline.clone()])
        .unwrap_err()
        .contains("save_conflict"));
    assert_eq!(fs::read_to_string(&path).unwrap(), metadata.to_string());
    baseline.reviewed = Some(read_workspace(root).unwrap().documents.remove(0));
    rename_checked(request, vec![baseline]).unwrap();
    let after: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(after["extension"], metadata["extension"]);
    assert_eq!(after["title"], "Reviewed");
}

/// A prepared journal must skip already-published new bytes and refuse an unrelated arrival.
#[test]
fn creates_recover_without_replacing_a_racing_writer() {
    use storytelling_ai_canvas_lib::services::project_store::{
        atomic_write::SaveTransaction, project_lifecycle::open_project,
    };
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Recovery").unwrap();
    let root = Path::new(&project.path);
    let path = root.join("stories/story-main/manuscript/recovery.md");
    let manifest = root.join("storywriter.project.json");
    let original = fs::read_to_string(&manifest).unwrap();
    let mut after: serde_json::Value = serde_json::from_str(&original).unwrap();
    after["active_document_id"] = serde_json::Value::Null;
    let mut tx = SaveTransaction::begin(root).unwrap();
    tx.stage(&path, None, "imported".into()).unwrap();
    tx.stage(&manifest, Some(original.clone()), after.to_string()).unwrap();
    tx.prepare().unwrap();
    drop(tx);
    fs::write(&path, "external").unwrap();
    assert!(open_project(root).unwrap_err().contains("save_conflict"));
    assert_eq!(fs::read_to_string(&path).unwrap(), "external");
    assert_eq!(fs::read_to_string(&manifest).unwrap(), original);
    // Simulate the first successful link followed by a process crash before the manifest.
    fs::write(&path, "imported").unwrap();
    let recovered = open_project(root).unwrap();
    assert!(recovered.metadata["active_document_id"].is_null());
    assert!(!root.join("revisions/.pending-editor-save").exists());
    assert_eq!(fs::read_to_string(&path).unwrap(), "imported");
}

/// A story dialog cannot overwrite a newer edit even with a correct project and story ID.
#[test]
fn stale_story_dialog_leaves_current_metadata_intact() {
    use storytelling_ai_canvas_lib::{
        models::document_store_story_metadata::UpdateStoryMetadataRequest,
        services::{
            document_store::story_metadata::update_checked,
            project_store::project_lifecycle::read_workspace,
        },
    };
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Story").unwrap();
    let root = &project.path;
    let reviewed = read_workspace(root).unwrap().stories.remove(0);
    let request = UpdateStoryMetadataRequest {
        project_path: root.clone(),
        story_id: reviewed.id.clone(),
        name: "Reviewed".into(),
        kind: reviewed.kind.clone(),
        status: reviewed.status.clone(),
        logline: "logline".into(),
        timeline_anchor: None,
    };
    let path = Path::new(root).join("stories/story-main/story.json");
    let mut data = serde_json::to_value(&reviewed).unwrap();
    data["logline"] = serde_json::json!("External");
    data["custom"] = serde_json::json!(42);
    fs::write(&path, data.to_string()).unwrap();
    assert!(update_checked(request.clone(), Some(reviewed)).unwrap_err().contains("save_conflict"));
    assert_eq!(fs::read_to_string(&path).unwrap(), data.to_string());
    update_checked(request, Some(read_workspace(root).unwrap().stories.remove(0))).unwrap();
    let after: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(after["custom"], 42);
    assert_eq!(after["logline"], "logline");
}

/// A conflict after preparing, before any source publication, cannot wedge ordinary retries.
/// A different pending journal is never ours to discard.
#[test]
fn changed_body_during_metadata_publication_keeps_retries_available() {
    use storytelling_ai_canvas_lib::services::project_store::atomic_write::SaveTransaction;
    for replaced in [false, true] {
        let temp = tempfile::tempdir().unwrap();
        let project = create_project(temp.path(), "Conflict").unwrap();
        let root = Path::new(&project.path);
        let body = root.join("stories/story-main/manuscript/chapter-1.md");
        let metadata = body.with_extension("json");
        let original = fs::read_to_string(&metadata).unwrap();
        let content = fs::read_to_string(&body).unwrap();
        let mut tx = SaveTransaction::begin(root).unwrap();
        tx.stage(&body, Some(content.clone()), content).unwrap();
        tx.stage(&metadata, Some(original.clone()), format!("{original}\n")).unwrap();
        tx.prepare().unwrap();
        let pending = root.join("revisions/.pending-editor-save");
        fs::write(&body, "external change").unwrap();
        if replaced {
            fs::write(&pending, "replacement journal").unwrap();
        }
        assert!(tx.commit().unwrap_err().contains("save_conflict"));
        assert_eq!(fs::read_to_string(&body).unwrap(), "external change");
        assert_eq!(fs::read_to_string(&metadata).unwrap(), original);
        if replaced {
            assert_eq!(fs::read_to_string(&pending).unwrap(), "replacement journal");
        } else {
            assert!(!pending.exists());
            let baseline = guard(&project.path, "chapter-1");
            rename_checked(
                RenameChapterRequest {
                    project_path: project.path.clone(),
                    story_id: "story-main".into(),
                    document_id: "chapter-1".into(),
                    title: "Retry".into(),
                },
                vec![baseline],
            )
            .unwrap();
        }
    }
}

/// Byte-identical chapters do not authorize actions in a replacement or relocated project.
/// A pending write remains untouched until deliberate recovery, even for the correct owner.
#[test]
fn desktop_chapter_actions_require_the_opened_owner_before_recovery() {
    use storytelling_ai_canvas_lib::cmd::document_store_chapter_organization::ipc;
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Opened chapter").unwrap();
    let root = Path::new(&project.path);
    let resolved = fs::canonicalize(root).unwrap();
    let guard = guard(&project.path, "chapter-1");
    let path = root.join("stories/story-main/manuscript/chapter-1.json");
    let original = fs::read(&path).unwrap();
    let journal = root.join("revisions/.pending-editor-save");
    let proposed = RenameChapterRequest {
        project_path: project.path.clone(), story_id: "story-main".into(),
        document_id: "chapter-1".into(), title: "Reviewed title".into(),
    };
    let order = ReorderChaptersRequest {
        project_path: project.path.clone(), story_id: "story-main".into(),
        ordered_document_ids: vec!["chapter-1".into()],
    };
    let check_rejected = |id: &str, location: &Path| {
        assert!(ipc::rename_chapter(proposed.clone(), vec![guard.clone()], id.into(), location.into())
            .unwrap_err().contains("save_conflict"));
        assert!(ipc::reorder_chapters(order.clone(), vec![guard.clone()], id.into(), location.into())
            .unwrap_err().contains("save_conflict"));
        assert_eq!(fs::read(&path).unwrap(), original);
    };
    check_rejected("replacement", &resolved);
    check_rejected(&project.id.to_string(), temp.path());
    fs::write(&journal, "pending").unwrap();
    check_rejected("replacement", &resolved);
    check_rejected(&project.id.to_string(), &resolved);
    assert_eq!(fs::read_to_string(&journal).unwrap(), "pending");
    fs::remove_file(&journal).unwrap();
    let renamed = ipc::rename_chapter(proposed, vec![guard], project.id.to_string(), resolved.clone()).unwrap();
    assert_eq!(renamed.result.document.title, "Reviewed title");
    ipc::reorder_chapters(order, vec![self::guard(&project.path, "chapter-1")], project.id.to_string(), resolved).unwrap();
}

/// Absent and empty companions are distinct. Test both interruption points, an
/// independent disk edit, and rejection of removals from legacy unbound journals.
#[test]
fn only_bound_optional_facts_can_be_removed_or_replayed() {
    use storytelling_ai_canvas_lib::services::project_store::atomic_write::SaveTransaction;
    let temp = tempfile::tempdir().unwrap();
    let project = create_project(temp.path(), "Absent facts").unwrap();
    let root = Path::new(&project.path);
    let facts = root.join("world/entries/owner.facts.jsonl");
    let body = root.join("stories/story-main/manuscript/chapter-1.md");
    let journal = root.join("revisions/.pending-editor-save");
    for already_removed in [false, true] {
        fs::write(&facts, "original").unwrap();
        let mut tx = SaveTransaction::begin(root).unwrap();
        assert!(tx.remove_facts(&body, String::new()).is_err());
        tx.remove_facts(&facts, "original".into()).unwrap();
        tx.prepare().unwrap();
        drop(tx);
        if already_removed {
            fs::remove_file(&facts).unwrap();
        }
        drop(SaveTransaction::begin(root).unwrap());
        assert!(!facts.exists() && !journal.exists());
    }
    // A concurrently created companion must never be mistaken for a removable file.
    let mut guard = SaveTransaction::begin(root).unwrap();
    guard.expect_absent_facts(&facts).unwrap();
    guard.prepare().unwrap();
    fs::write(&facts, "new facts").unwrap();
    assert!(guard.commit().is_err());
    assert_eq!(fs::read_to_string(&facts).unwrap(), "new facts");
    fs::write(&facts, "").unwrap();
    let mut tx = SaveTransaction::begin(root).unwrap();
    tx.remove_facts(&facts, String::new()).unwrap();
    tx.prepare().unwrap();
    fs::write(&facts, "external").unwrap();
    assert!(tx.commit().is_err());
    assert_eq!(fs::read_to_string(&facts).unwrap(), "external");
    let forged = serde_json::json!([{"relative":"world/entries/owner.facts.jsonl","before":"external","after":null}]);
    fs::write(&journal, forged.to_string()).unwrap();
    assert!(SaveTransaction::begin(root).is_err());
    assert_eq!(fs::read_to_string(&facts).unwrap(), "external");
    assert!(journal.exists() && body.exists());
}
