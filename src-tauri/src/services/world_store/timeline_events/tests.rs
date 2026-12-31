//! Regression coverage for independent readers, reviewed deletion and durable event identities.
use super::*;
use crate::services::project_store::{backup, project_lifecycle::create_project};
use serde_json::{json, Value};
use std::fs;

/// Open a real temporary project, with the same captured identity the desktop supplies.
fn book() -> (tempfile::TempDir, TimelineEventsRequest) {
    let tmp = tempfile::tempdir().unwrap();
    let project = create_project(tmp.path(), "Siege").unwrap();
    let owner = TimelineEventsRequest::from(&read_workspace(project.path).unwrap());
    (tmp, owner)
}

/// Repeated and colliding titles must never control the identity allocator.
fn create(owner: &TimelineEventsRequest, title: &str, year: i32) -> CreateTimelineEventRequest {
    CreateTimelineEventRequest {
        owner: owner.clone(),
        title: title.into(),
        description: String::new(),
        date_mode: "exact".into(),
        year: Some(year),
        time_order: Some(3),
        relative_to_event_id: None,
        tags: vec![],
    }
}

/// Build a deletion from the same preview the desktop displays.
fn deletion(owner: &TimelineEventsRequest, event: &TimelineEvent) -> DeleteTimelineEventRequest {
    let review =
        PreviewTimelineEventRemovalRequest { owner: owner.clone(), reviewed_event: event.clone() };
    let preview = preview_timeline_event_removal(review.clone()).unwrap();
    DeleteTimelineEventRequest { review, impact_version: preview.impact_version }
}

/// Change a single field without reserializing other fixture data through production models.
fn set(path: &Path, field: &str, value: Value) {
    let mut row: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    row[field] = value;
    fs::write(path, row.to_string()).unwrap();
}

/// An active date edit invalidates both older edits and an already confirmed removal, even
/// for an external editor that kept the old timestamp. A substituted project also fails.
#[test]
fn stale_writers_and_substituted_projects_preserve_newer_bytes() {
    let (_tmp, owner) = book();
    let old = create_timeline_event(create(&owner, "Siege", 800)).unwrap().events.remove(0);
    let removal = deletion(&owner, &old);
    let mut edit = UpdateTimelineEventRequest {
        owner: owner.clone(),
        reviewed_event: old.clone(),
        event: old.clone(),
    };
    edit.event.year = Some(850);
    let newer = update_timeline_event(edit.clone()).unwrap().events.remove(0);
    assert_eq!(newer.id, old.id);
    let file = timeline_events_path(&owner.project_path);
    set(&file, "updated_at", json!(old.updated_at));
    let bytes = fs::read(&file).unwrap();
    edit.event.year = Some(800);
    edit.event.title = "Stale".into();
    assert!(update_timeline_event(edit).unwrap_err().contains("save_conflict"));
    assert!(delete_timeline_event(removal.clone()).unwrap_err().contains("save_conflict"));
    assert!(preview_timeline_event_removal(removal.review).is_err());
    let (_other, other) = book();
    for wrong in [
        TimelineEventsRequest { project_id: other.project_id, ..owner.clone() },
        TimelineEventsRequest { resolved_root: other.resolved_root, ..owner.clone() },
    ] {
        assert!(create_timeline_event(create(&wrong, "Unauthorized", 0)).is_err());
        assert!(list_timeline_events(wrong).is_err());
    }
    assert_eq!(fs::read(&file).unwrap(), bytes);
}

/// A reference added during confirmation invalidates deletion. Once reviewed, removing an
/// event never rewrites its consumers, even through a backup and fresh-folder restore.
#[test]
fn restored_story_and_scene_keep_their_unresolved_id_after_recreation() {
    let (tmp, owner) = book();
    let root = Path::new(&owner.project_path);
    // Start with an actual legacy slug, not just a second new-format UUID.
    create_timeline_event(create(&owner, "Siege", 100)).unwrap();
    set(&timeline_events_path(root), "id", json!("event_siege"));
    let old = read_timeline_events(root).unwrap().remove(0);
    let story = root.join("stories/story-main/story.json");
    let chapter = root.join("stories/story-main/manuscript/chapter-1.json");
    let earlier = deletion(&owner, &old);
    set(&story, "timeline_anchor", json!(format!("event:{}:2", old.id)));
    set(
        &chapter,
        "scene_structure",
        json!({"schema":1,"source":"detached","records":[{
            "id":"scene-one","index":null,"digest":"unassigned","prefix":"","suffix":"",
            "plan":{"event":old.id,"offset":2,"title":"Flight"}
        }]}),
    );
    assert!(delete_timeline_event(earlier.clone()).unwrap_err().contains("save_conflict"));
    let preview = preview_timeline_event_removal(earlier.review.clone()).unwrap();
    assert_eq!(preview.references.len(), 2);
    assert!(preview.blockers.is_empty());
    delete_timeline_event(DeleteTimelineEventRequest {
        impact_version: preview.impact_version,
        ..earlier
    })
    .unwrap();
    for title in ["Siege!!!", "Siege"] {
        let created = create_timeline_event(create(&owner, title, 800)).unwrap();
        assert!(created.events.iter().all(|event| event.id != old.id));
    }
    let copy = tmp.path().join("backup");
    let restored = tmp.path().join("restored");
    backup::create_backup(root, &copy).unwrap();
    backup::restore_backup(&copy, &restored).unwrap();
    for path in [root, restored.as_path()] {
        let ws = read_workspace(path).unwrap();
        assert!(ws.timeline_events.iter().all(|event| event.id != old.id));
        assert_eq!(ws.stories[0].timeline_anchor, Some(format!("event:{}:2", old.id)));
        assert_eq!(
            fs::read(path.join("stories/story-main/manuscript/chapter-1.json")).unwrap(),
            fs::read(&chapter).unwrap()
        );
    }
}

/// Changing the number of matches for a legacy title can silently attach an orphan or
/// collapse an ambiguous title to one candidate. Require explicit story repair first.
#[test]
fn legacy_title_references_require_author_repair_before_changing_the_match_set() {
    let (_tmp, owner) = book();
    let event = create_timeline_event(create(&owner, "Battle: East", 1)).unwrap().events.remove(0);
    let story = Path::new(&owner.project_path).join("stories/story-main/story.json");
    set(&story, "timeline_anchor", json!("relative:Battle: East:-2"));
    let removal = deletion(&owner, &event);
    assert!(!preview_timeline_event_removal(removal.review.clone()).unwrap().blockers.is_empty());
    assert!(delete_timeline_event(removal).is_err());
    assert!(create_timeline_event(create(&owner, "Battle: East", 8)).is_err());
    let mut renamed = event.clone();
    renamed.title = "Victory".into();
    let edit = UpdateTimelineEventRequest {
        owner: owner.clone(),
        reviewed_event: event.clone(),
        event: renamed,
    };
    assert!(update_timeline_event(edit.clone()).is_err());
    set(&story, "timeline_anchor", json!(format!("event:{}:-2", event.id)));
    assert_eq!(update_timeline_event(edit).unwrap().events[0].id, event.id);
    set(&story, "timeline_anchor", json!("relative:Battle: East:-2"));
    assert!(create_timeline_event(create(&owner, "Battle: East", 8)).is_err());
}

/// Simulate interruption after publishing a real journal. An earlier reviewed action may
/// not replay it implicitly. Reopening rolls forward and invalidates the obsolete event.
#[test]
fn pending_timeline_write_requires_reopen_before_review() {
    let (_tmp, owner) = book();
    let root = Path::new(&owner.project_path);
    let old = create_timeline_event(create(&owner, "Siege", 100)).unwrap().events.remove(0);
    let request = deletion(&owner, &old);
    let path = timeline_events_path(root);
    let raw = fs::read_to_string(&path).unwrap();
    let newer = TimelineEvent { description: "Later evidence".into(), ..old };
    let mut tx =
        SaveTransaction::begin_review(root, &owner.project_id, Path::new(&owner.resolved_root))
            .unwrap();
    tx.stage(&path, Some(raw.clone()), serde_json::to_string(&newer).unwrap()).unwrap();
    tx.prepare().unwrap();
    drop(tx);
    assert!(delete_timeline_event(request.clone()).unwrap_err().contains("Reopen"));
    assert_eq!(fs::read_to_string(&path).unwrap(), raw);
    crate::services::project_store::project_lifecycle::open_project(root).unwrap();
    assert_eq!(read_timeline_events(root).unwrap(), vec![newer]);
    assert!(delete_timeline_event(request).unwrap_err().contains("save_conflict"));
}

/// The IPC must reject the old unguarded wire shape; serializing a full reviewed payload
/// must also keep the owner and event flattened where the renderer sends them.
#[test]
fn deletion_requires_the_complete_flattened_review() {
    let (_tmp, owner) = book();
    let event = create_timeline_event(create(&owner, "Siege", 100)).unwrap().events.remove(0);
    let review = deletion(&owner, &event);
    let wire = serde_json::to_value(&review).unwrap();
    assert_eq!(wire["project_id"], owner.project_id);
    assert_eq!(wire["resolved_root"], owner.resolved_root);
    assert_eq!(wire["reviewed_event"]["id"], event.id);
    assert_eq!(serde_json::from_value::<DeleteTimelineEventRequest>(wire).unwrap(), review);
    assert!(serde_json::from_value::<DeleteTimelineEventRequest>(
        json!({"project_path":owner.project_path, "event_id":event.id})
    )
    .is_err());
}
