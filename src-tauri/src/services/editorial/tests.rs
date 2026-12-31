//! Exercise the owner-bound editorial store through its serialized desktop request shapes.
use super::*;
use serde_json::{json, Value};

/// Build a saved workspace in a fresh project with a real manuscript owner.
fn book() -> (tempfile::TempDir, Owner) {
    let temp = tempfile::tempdir().unwrap();
    let project =
        crate::services::project_store::project_lifecycle::create_project(temp.path(), "Editing")
            .unwrap();
    let root = PathBuf::from(project.path);
    let owner = Owner {
        project_id: crate::services::project_store::manifest_repository::read_manifest(&root)
            .unwrap()
            .id,
        resolved_root: fs::canonicalize(&root).unwrap(),
        project_path: root,
    };
    (temp, owner)
}

/// Exercise every change through its serde shape, as the desktop command would.
fn apply(owner: &Owner, version: &str, change: Value) -> Result<Snapshot, String> {
    update(Update {
        owner: owner.clone(),
        version: version.into(),
        change: serde_json::from_value(change).unwrap(),
    })
}

/// Saved version and raw draft offsets must both agree. Do not accept byte offsets.
fn target(owner: &Owner, prefix: &str, quote: &str, after: &str) -> Value {
    let chapter = Chapter::load(&owner.project_path, "story-main", "chapter-1").unwrap();
    let start = prefix.encode_utf16().count();
    json!({"story_id":"story-main","document_id":"chapter-1","disk_version":chapter.version(),
        "content":format!("{prefix}{quote}{after}"),"start":start,"end":start+quote.encode_utf16().count(),"quote":quote})
}

/// Minimal private task without a passage.
fn task() -> Value {
    json!({"kind":"task","origin":"author","title":"Review ending","story_id":"story-main","priority":"normal","status":"open"})
}

/// Create a second story with the same chapter slug to force qualified ownership.
fn duplicate(owner: &Owner) {
    crate::services::document_store::create_stories::create_story(serde_json::from_value(json!({
        "project_path":owner.project_path,"name":"Other","kind":"novel","status":"draft","logline":""
    })).unwrap()).unwrap();
}

/// Each note kind preserves the second of two matching quotes and no surrounding
/// draft outside the bounded anchor. Reopening does not require a current source.
#[test]
fn review_types_keep_exact_raw_anchors_and_require_explicit_reattachment() {
    let (_temp, owner) = book();
    let root = &owner.project_path;
    let mut data = load(owner.clone()).unwrap();
    let path = root.join("revisions/editorial.json");
    assert!(!path.exists() && data.items.is_empty());
    let chapter = Chapter::load(root, "story-main", "chapter-1").unwrap();
    let prefix =
        "DRAFT-ONLY outside the twenty four neighboring characters. Same 🌊\r\nSame 🌊\r\n";
    let quote = "Same 🌊\r\nMoon";
    let selected = target(&owner, prefix, quote, ".\n");
    for kind in ["highlight", "comment", "bookmark", "note"] {
        let mut note = task();
        note["kind"] = json!("annotation");
        note["annotation_type"] = json!(kind);
        note["document_id"] = json!("chapter-1");
        data = apply(
            &owner,
            &data.version,
            json!({"action":"save_item","item":note,"target":selected}),
        )
        .unwrap();
        let saved = data.items.last().unwrap().anchor.as_ref().unwrap();
        assert_eq!(saved.start, prefix.encode_utf16().count());
        assert_eq!(saved.quote, quote);
        assert_eq!(
            saved.version,
            crate::models::story_memory::source_version(selected["content"].as_str().unwrap())
        );
    }
    let untouched = Chapter::load(root, "story-main", "chapter-1").unwrap();
    assert_eq!(untouched.body, chapter.body);
    assert_eq!(untouched.raw, chapter.raw);
    assert!(!fs::read_to_string(&path).unwrap().contains("DRAFT-ONLY"));
    let first = &data.items[0];
    let mut linked = task();
    linked["origin"] = json!("annotation");
    linked["origin_key"] = json!(first.id);
    linked["document_id"] = json!("chapter-1");
    let linked_data =
        apply(&owner, &data.version, json!({"action":"save_item","item":linked})).unwrap();
    assert_eq!(linked_data.items[4].anchor, first.anchor);
    crate::services::project_store::project_lifecycle::save_document(
        root,
        "story-main",
        "chapter-1",
        "Different passage.",
    )
    .unwrap();
    let reopened = load(owner.clone()).unwrap();
    let mut revised = json!(reopened.items[0]);
    revised["status"] = json!("deferred");
    let pending =
        apply(&owner, &reopened.version, json!({"action":"save_item","item":revised})).unwrap();
    assert_eq!(pending.items[0].anchor, first.anchor);
    assert!(apply(
        &owner,
        &pending.version,
        json!({"action":"save_item","item":revised,"target":selected})
    )
    .is_err());
    let mut forged = revised.clone();
    forged["anchor"]["quote"] = json!("Fake location");
    assert!(apply(&owner, &pending.version, json!({"action":"save_item","item":forged})).is_err());
    let newer = target(&owner, "Different ", "passage", ".");
    let reattached = apply(
        &owner,
        &pending.version,
        json!({"action":"save_item","item":revised,"target":newer}),
    )
    .unwrap();
    assert_eq!(reattached.items[0].anchor.as_ref().unwrap().quote, "passage");
    assert_eq!(reattached.items[4].anchor, first.anchor);
}

/// Stale, ambiguous or redirected input must leave even the first file absent.
#[test]
fn invalid_projection_and_project_owner_cannot_create_a_sidecar() {
    let (temp, owner) = book();
    let before = load(owner.clone()).unwrap();
    let mut item = task();
    item["document_id"] = json!("chapter-1");
    let mut proposed = target(&owner, "🌊\r\n", "Blue", ".");
    for (start, end, quote) in
        [(1, 2, "?"), (3, 5, "\nB"), (0, 3, "🌊\r"), (4, 8, "pink"), (0, 99, "x")]
    {
        proposed["start"] = json!(start);
        proposed["end"] = json!(end);
        proposed["quote"] = json!(quote);
        assert!(apply(
            &owner,
            &before.version,
            json!({"action":"save_item","item":item,"target":proposed})
        )
        .is_err());
    }
    let mut other = owner.clone();
    other.resolved_root = temp.path().to_path_buf();
    assert!(load(other.clone()).is_err());
    assert!(apply(&other, &before.version, json!({"action":"save_item","item":item})).is_err());
    other.resolved_root.clone_from(&owner.resolved_root);
    other.project_id = Uuid::new_v4().to_string();
    assert!(apply(&other, &before.version, json!({"action":"save_item","item":item})).is_err());
    let mut stale = target(&owner, "", "Exact", "");
    stale["story_id"] = json!("story-other");
    assert!(apply(
        &owner,
        &before.version,
        json!({"action":"save_item","item":item,"target":stale})
    )
    .is_err());
    item["origin"] = json!("feedback");
    assert!(apply(&owner, &before.version, json!({"action":"save_item","item":item})).is_err());
    assert!(!owner.project_path.join("revisions/editorial.json").exists());
}

/// One bad sibling, stale form or duplicate provenance cannot overwrite valid work.
#[test]
fn pass_links_dates_duplicate_sources_and_batch_conflicts_are_checked_together() {
    let (_temp, owner) = book();
    duplicate(&owner);
    let empty = load(owner.clone()).unwrap();
    let pass = json!({"story_id":"story-main","name":"Line edit","kind":"line_edit","status":"active","due_date":"2028-02-29"});
    let data = apply(&owner, &empty.version, json!({"action":"save_pass","pass":pass})).unwrap();
    let mut item = task();
    item["pass_id"] = json!(data.passes[0].id);
    item["origin"] = json!("craft");
    item["origin_key"] = json!("chapter-one-opening");
    let mut bad = item.clone();
    bad["story_id"] = json!("story-other");
    assert!(apply(
        &owner,
        &data.version,
        json!({"action":"save_items","entries":[{"item":item},{"item":bad}]})
    )
    .is_err());
    bad = item.clone();
    bad["due_date"] = json!("2027-02-29");
    assert!(apply(&owner, &data.version, json!({"action":"save_item","item":bad})).is_err());
    assert!(apply(&owner, &empty.version, json!({"action":"save_item","item":item}))
        .unwrap_err()
        .contains("save_conflict"));
    let created = apply(&owner, &data.version, json!({"action":"save_item","item":item})).unwrap();
    assert!(apply(&owner, &created.version, json!({"action":"save_item","item":item}))
        .unwrap_err()
        .contains("Duplicate"));
    let delete = json!({"action":"delete_pass","id":data.passes[0].id});
    assert!(apply(&owner, &created.version, delete.clone()).is_err());
    let mut edited = json!(created.items[0]);
    edited["origin_key"] = json!("unrelated");
    assert!(apply(&owner, &created.version, json!({"action":"save_item","item":edited})).is_err());
    let removed =
        apply(&owner, &created.version, json!({"action":"delete_item","id":created.items[0].id}))
            .unwrap();
    let final_data = apply(&owner, &removed.version, delete).unwrap();
    assert!(final_data.passes.is_empty() && final_data.items.is_empty());
}

/// A legacy decision has no fresh evidence. Only a uniquely owned, unchanged
/// source may become a task, without consuming or modifying the original decision.
#[test]
fn plans_remain_read_only_and_deduplicate_with_current_findings() {
    let (_temp, owner) = book();
    let path = owner.project_path.join("ai/continuity-issue-states.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut state = json!({"document_id":"chapter-1","issue_id":"finding_A","status":"planned_revision","note":"Check dates","updated_at":"2027-01-01"});
    fs::write(&path, json!({"issues":[state]}).to_string()).unwrap();
    let data = load(owner.clone()).unwrap();
    let import = |data: &Snapshot| json!({"action":"import_plan","plan_key":json!(data.planned_revisions)[0]["plan_key"],"story_id":"story-main","title":"Review plan","body":"Check dates"});
    let saved = apply(&owner, &data.version, import(&data)).unwrap();
    assert!(saved.items[0].anchor.is_none());
    assert_eq!(saved.items[0].origin_key.as_deref(), Some("finding_A"));
    assert!(apply(&owner, &saved.version, import(&saved)).is_err());
    let removed =
        apply(&owner, &saved.version, json!({"action":"delete_item","id":saved.items[0].id}))
            .unwrap();
    duplicate(&owner);
    assert!(apply(&owner, &removed.version, import(&removed)).is_err());
    state["source"] = json!({"project_id":owner.project_id,"kind":"manuscript","story_id":"story-main","document_id":"chapter-1"});
    let bytes = json!({"issues":[state]}).to_string();
    fs::write(&path, &bytes).unwrap();
    assert!(apply(&owner, &removed.version, import(&removed)).is_err());
    let qualified = load(owner.clone()).unwrap();
    assert_eq!(apply(&owner, &qualified.version, import(&qualified)).unwrap().items.len(), 1);
    assert_eq!(fs::read_to_string(&path).unwrap(), bytes);
    fs::write(&path, "{").unwrap();
    let damaged = load(owner).unwrap();
    assert!(damaged.planned_warning.is_some() && damaged.items.len() == 1);
}

/// An interrupted journal must recover the exact editorial sidecar. Backups copy
/// only canonical milestone filenames, never arbitrary neighboring scratch files.
#[test]
fn recovery_and_backup_keep_editorial_data_and_immutable_milestones() {
    use crate::services::project_store::backup::{create_backup, restore_backup};
    let (temp, owner) = book();
    let root = &owner.project_path;
    let path = root.join("revisions/editorial.json");
    let empty = load(owner.clone()).unwrap();
    let data = apply(&owner, &empty.version, json!({"action":"save_item","item":task()})).unwrap();
    let original = fs::read_to_string(&path).unwrap();
    let updated = original.replace("Review ending", "Review introduction");
    {
        let mut tx =
            SaveTransaction::begin_review(root, &owner.project_id, &owner.resolved_root).unwrap();
        tx.stage(&path, Some(original), updated.clone()).unwrap();
        tx.prepare().unwrap();
    }
    assert!(apply(&owner, &data.version, json!({"action":"save_item","item":task()})).is_err());
    assert_eq!(load(owner.clone()).unwrap().items[0].title, "Review introduction");
    let dir = root.join("revisions/milestones");
    fs::create_dir_all(&dir).unwrap();
    let name = format!("{}.json", Uuid::new_v4());
    fs::write(dir.join(&name), "snapshot bytes").unwrap();
    fs::write(dir.join("scratch.json"), "ignored").unwrap();
    let backup = temp.path().join("Backup");
    create_backup(root, &backup).unwrap();
    let restored = temp.path().join("Restored");
    restore_backup(&backup, &restored).unwrap();
    assert_eq!(fs::read_to_string(restored.join("revisions/editorial.json")).unwrap(), updated);
    assert_eq!(
        fs::read_to_string(restored.join("revisions/milestones").join(name)).unwrap(),
        "snapshot bytes"
    );
    assert!(!restored.join("revisions/milestones/scratch.json").exists());
}

/// Malformed or newer data stays available for repair instead of being overwritten.
#[test]
fn unknown_or_damaged_sidecars_are_never_reinitialized() {
    let (_temp, owner) = book();
    let path = owner.project_path.join("revisions/editorial.json");
    let empty = load(owner.clone()).unwrap();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let other = json!({"project_id":Uuid::new_v4(),"items":[],"passes":[]}).to_string();
    let newer = json!({"project_id":owner.project_id,"items":[],"passes":[],"future_options":true})
        .to_string();
    for damaged in ["{", &other, &newer] {
        fs::write(&path, damaged).unwrap();
        assert!(load(owner.clone()).is_err());
        assert!(apply(&owner, &empty.version, json!({"action":"save_item","item":task()})).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), damaged);
    }
}
