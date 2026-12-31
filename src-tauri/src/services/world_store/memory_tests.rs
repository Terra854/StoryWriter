//! Offline regressions for entity identity, author decisions and temporal evidence.
use super::{
    create_world_categories::create_world_category, create_world_entries::create_world_entry,
    delete_world_entries::delete_world_entry, edit_world_entries::*, fact_policy::*,
};
use crate::models::{
    story_memory::ScenePolicy,
    timeline::TimelineEvent,
    world_fact::WorldFact,
    world_store_create_world_categories::CreateWorldCategoryRequest,
    world_store_create_world_entries::CreateWorldEntryRequest,
    world_store_delete_world_entries::DeleteWorldEntryRequest,
    world_store_edit_world_entries::{ReadWorldEntryRequest, ReviewWorldFactRequest},
};
use crate::services::{project_store::project_lifecycle, timeline::validate_chronology};
use std::path::Path;

/// Reuse the same name and category to force the allocator to encounter the retired slug.
pub(crate) fn fixture() -> (tempfile::TempDir, CreateWorldEntryRequest, String) {
    let tmp = tempfile::tempdir().unwrap();
    let project_path = project_lifecycle::create_project(tmp.path(), "Review").unwrap().path;
    let category_id = create_world_category(CreateWorldCategoryRequest {
        project_path: project_path.clone(),
        name: "Person".into(),
        plural_name: None,
        icon_key: "user".into(),
        accent_color: "#d8a76f".into(),
    })
    .unwrap()
    .category
    .id;
    let request = CreateWorldEntryRequest {
        project_path,
        category_id,
        name: "Nara".into(),
        status: "draft".into(),
        summary: String::new(),
    };
    let id = create_world_entry(request.clone()).unwrap().entry.id;
    (tmp, request, id)
}

/// A recreated entry must never take over an earlier identity.
#[test]
fn retiring_an_entry_keeps_the_first_slug_and_never_recycles_it() {
    let (_tmp, request, id) = fixture();
    assert_eq!(id, "entry_nara");
    delete_world_entry(DeleteWorldEntryRequest {
        project_path: request.project_path.clone(),
        entry_id: id.clone(),
    })
    .unwrap();
    assert_ne!(create_world_entry(request).unwrap().entry.id, id);
}

/// Simulate a dated author decision without assuming order in the manuscript.
fn claim(id: &str, status: &str, from: i32, to: i32) -> WorldFact {
    serde_json::from_value(serde_json::json!({"entry_id":"e","id":id,"predicate":"home","value":id,"source":"Notes","status":status,"valid_from":from,"valid_to":to,"confidence":1.0})).unwrap()
}

/// Flashbacks consult the selected year. A competing authority and an unknown status cannot win.
#[test]
fn scene_year_authority_and_viewpoint_stay_independent() {
    let mut facts = vec![
        claim("first", "accepted", 1, 10),
        claim("second", "accepted", 11, 20),
        claim("third", "proposed", 1, 20),
        claim("retired", "rejected", 1, 20),
        claim("legacy", "mystery", 1, 20),
    ];
    let policy = ScenePolicy {
        mode: "scene".into(),
        cutoff: Some(5),
        cutoff_order: None,
        viewpoint_id: Some("e".into()),
    };
    let states = classify_facts(&facts, Some(&policy));
    assert_eq!(
        states.iter().map(|s| s.classification.as_str()).collect::<Vec<_>>(),
        ["accepted", "future", "proposed", "rejected", "invalid"]
    );
    assert!(states[0].eligible && !states[0].viewpoint_known);
    assert_eq!(
        classify_facts(&facts, Some(&ScenePolicy { cutoff: Some(11), ..policy.clone() }))[0]
            .classification,
        "expired"
    );
    assert!(
        !classify_facts(&facts, Some(&ScenePolicy { cutoff: None, ..policy.clone() }))[0].eligible
    );
    facts.push(claim("other", "accepted", 1, 5));
    assert_eq!(classify_facts(&facts, Some(&policy))[0].classification, "disputed");
    facts.push(facts[0].clone());
    assert_eq!(classify_facts(&facts, None)[0].classification, "invalid");
}

/// Relative event links must have a complete acyclic route to their parent.
#[test]
fn chronology_disallows_cycles_or_orphans_including_after_deletion() {
    let event = |id: &str, parent: &str| -> TimelineEvent {
        serde_json::from_value(
            serde_json::json!({"id":id,"date_mode":"relative","relative_to_event_id":parent}),
        )
        .unwrap()
    };
    let mut events = vec![event("a", "b"), event("b", "a")];
    assert!(validate_chronology(&events).unwrap_err().contains("cycle"));
    events.pop();
    assert!(validate_chronology(&events).unwrap_err().contains("missing"));
}

/// A notes-only edit must preserve unknown record fields, invalid rows and duplicate identities.
/// A complete restore also reverses the metadata change and must not clean legacy data on the way.
#[test]
fn irregular_legacy_rows_are_inspectable_and_survive_prose_saves_and_restores() {
    use crate::models::revision::{ListRevisionsRequest, RestoreRevisionRequest};
    use crate::models::world_store_edit_world_entries::{UpdateWorldEntryRequest, WorldFactInput};
    use crate::services::revisions::revision_history::{list_revisions, restore_revision_checked};
    use std::fs;
    let (_tmp, request, id) = fixture();
    let project = request.project_path;
    let root = Path::new(&project);
    let metadata = root.join(format!("world/entries/{id}.json"));
    let facts = root.join(format!("world/entries/{id}.facts.jsonl"));
    let mut entry: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&metadata).unwrap()).unwrap();
    entry["future_field"] = serde_json::json!({"nested":"untouched"});
    let raw = serde_json::to_string(&entry).unwrap();
    fs::write(&metadata, &raw).unwrap();
    let mut legacy = claim("duplicate", "unexpected", 9, 1);
    legacy.entry_id = id.clone();
    legacy.extra.insert("legacy".into(), serde_json::json!({"more":true}));
    let line = serde_json::to_string(&legacy).unwrap();
    let original = format!("{line}\n{line}\n");
    fs::write(&facts, &original).unwrap();
    let details = read_world_entry(ReadWorldEntryRequest {
        project_path: project.clone(),
        entry_id: id.clone(),
    })
    .unwrap();
    assert!(details.assessments.iter().all(|s| s.classification == "invalid" && !s.eligible));
    let as_input = |fact: &WorldFact| {
        serde_json::from_value::<WorldFactInput>(serde_json::to_value(fact).unwrap()).unwrap()
    };
    let save = UpdateWorldEntryRequest {
        project_path: project.clone(),
        entry_id: id.clone(),
        category_id: request.category_id,
        name: "Changed".into(),
        aliases: vec![],
        status: "draft".into(),
        summary: "Updated".into(),
        notes: "New draft".into(),
        facts: details.facts.iter().map(as_input).collect(),
    };
    let saved = update_world_entry_with_revision(
        save.clone(),
        "manual",
        "Change notes",
        Some(&details.disk_version),
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&facts).unwrap(), original);
    assert!(fs::read_to_string(&metadata).unwrap().contains("future_field"));
    let mut duplicate = save;
    for fact in &mut duplicate.facts {
        fact.valid_from = Some(1);
        fact.status = Some("accepted".into())
    }
    assert!(update_world_entry(duplicate).unwrap_err().contains("Duplicate"));
    let revision = list_revisions(ListRevisionsRequest {
        project_path: project.clone(),
        target_type: "world_entry".into(),
        entry_id: Some(id),
        story_id: None,
        document_id: None,
    })
    .unwrap()
    .revisions
    .remove(0);
    let restored = restore_revision_checked(
        RestoreRevisionRequest {
            project_path: project.clone(),
            revision_id: revision.id,
            expected_current_content: Some(saved.notes),
        },
        Some(&saved.disk_version),
    )
    .unwrap()
    .restored_world_entry
    .unwrap();
    assert_eq!(restored.entry.name, "Nara");
    assert_eq!(restored.notes, details.notes);
    assert_eq!(fs::read_to_string(&metadata).unwrap(), raw);
    assert_eq!(fs::read_to_string(&facts).unwrap(), original);
}

/// A reviewed quote is tied to its actual text, not only to an author-entered description.
#[test]
fn modified_quotation_blocks_acceptance_but_can_be_rejected() {
    use crate::models::story_memory::{make_anchor, SourceKey};
    let (_tmp, request, id) = fixture();
    let path = request.project_path;
    let initial = read_world_entry(ReadWorldEntryRequest {
        project_path: path.clone(),
        entry_id: id.clone(),
    })
    .unwrap();
    project_lifecycle::save_document(&path, "story-main", "chapter-1", "Quay").unwrap();
    let anchor = make_anchor(
        SourceKey {
            project_id: initial.entry.project_id,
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
    let mut input = ReviewWorldFactRequest {
        story_context: None,
        cause_versions: Default::default(),
        project_path: path.clone(),
        entry_id: id,
        expected_disk_version: initial.disk_version,
        action: "propose".into(),
        fact_id: None,
        predicate: Some("home".into()),
        value: Some("Quay".into()),
        source: Some("Opening".into()),
        provenance: Some(anchor),
        valid_from: Some(0),
        valid_to: None,
        valid_from_order: None,
        valid_to_order: None,
    };
    let proposal = review_world_fact(input.clone()).unwrap();
    assert_eq!(proposal.facts[0].provenance, input.provenance);

    input.action = "accept".into();
    input.expected_disk_version = proposal.disk_version;
    input.fact_id = Some(proposal.facts[0].id.clone());
    let draft = crate::models::search_result::SearchLoadedDocument {
        story_id: "story-main".into(),
        document_id: "chapter-1".into(),
        title: "Opening".into(),
        content: String::new(),
        target_type: None,
    };
    assert!(review_world_fact_with_drafts(input.clone(), &[draft])
        .unwrap_err()
        .contains("Source changed"));
    project_lifecycle::save_document(&path, "story-main", "chapter-1", "Pier").unwrap();
    assert!(review_world_fact(input.clone()).unwrap_err().contains("Source changed"));
    input.action = "reject".into();
    assert_eq!(review_world_fact(input).unwrap().facts[0].status, "rejected");
}

/// A referenced event cannot be deleted, even when preserving the unrelated parent would be easier.
#[test]
fn dependent_event_prevents_deleting_its_parent() {
    use super::timeline_events::*;
    use crate::models::world_store_timeline_events::{
        CreateTimelineEventRequest, DeleteTimelineEventRequest, PreviewTimelineEventRemovalRequest,
    };
    let (_tmp, request, _id) = fixture();
    let path = request.project_path;
    let mut create = CreateTimelineEventRequest {
        owner: (&project_lifecycle::read_workspace(&path).unwrap()).into(),
        title: "Origin".into(),
        description: String::new(),
        date_mode: "exact".into(),
        year: Some(0),
        time_order: None,
        relative_to_event_id: None,
        tags: vec![],
    };
    let parent = create_timeline_event(create.clone()).unwrap().events.remove(0);
    create.title = "Sequel".into();
    create.date_mode = "relative".into();
    create.year = None;
    create.relative_to_event_id = Some(parent.id.clone());
    let review = PreviewTimelineEventRemovalRequest {
        owner: create.owner.clone(),
        reviewed_event: parent,
    };
    create_timeline_event(create).unwrap();
    let preview = preview_timeline_event_removal(review.clone()).unwrap();
    assert!(delete_timeline_event(DeleteTimelineEventRequest {
        review,
        impact_version: preview.impact_version,
    })
    .unwrap_err()
    .contains("missing"));
    assert_eq!(read_timeline_events(path).unwrap().len(), 2);
}

/// Stale accept requests cannot overwrite a rejection. Recover the original facts from the journaled revision.
#[test]
fn approved_changes_are_guarded_and_reversible() {
    use crate::models::revision::{
        ListRevisionsRequest, PreviewRevisionRequest, RestoreRevisionRequest,
    };
    use crate::services::revisions::revision_history::*;
    let (_tmp, request, id) = fixture();
    let path = request.project_path;
    let read = || {
        read_world_entry(ReadWorldEntryRequest { project_path: path.clone(), entry_id: id.clone() })
            .unwrap()
    };
    let input = ReviewWorldFactRequest {
        story_context: None,
        cause_versions: Default::default(),
        project_path: path.clone(),
        entry_id: id.clone(),
        expected_disk_version: read().disk_version,
        action: "propose".into(),
        fact_id: None,
        predicate: Some("home".into()),
        value: Some("Quay".into()),
        source: Some("Chapter one".into()),
        provenance: None,
        valid_from: Some(1),
        valid_to: Some(4),
        valid_from_order: None,
        valid_to_order: None,
    };
    let proposed = review_world_fact(input.clone()).unwrap();
    assert_eq!(proposed.facts[0].status, "proposed");
    let decision = ReviewWorldFactRequest {
        action: "accept".into(),
        fact_id: Some(proposed.facts[0].id.clone()),
        expected_disk_version: proposed.disk_version.clone(),
        ..input
    };
    let saved = review_world_fact(decision.clone()).unwrap();
    assert_eq!(saved.facts[0].status, "accepted");
    assert!(review_world_fact(ReviewWorldFactRequest { action: "reject".into(), ..decision })
        .unwrap_err()
        .contains("save_conflict"));
    let revisions = list_revisions(ListRevisionsRequest {
        project_path: path.clone(),
        target_type: "world_entry".into(),
        entry_id: Some(id.clone()),
        story_id: None,
        document_id: None,
    })
    .unwrap()
    .revisions;
    assert_eq!(revisions.len(), 2);
    let preview = preview_revision(PreviewRevisionRequest {
        project_path: path.clone(),
        revision_id: revisions[0].id.clone(),
    })
    .unwrap();
    assert!(preview.world_snapshot.is_some());
    let restore = RestoreRevisionRequest {
        project_path: path.clone(),
        revision_id: revisions[0].id.clone(),
        expected_current_content: Some(saved.notes),
    };
    assert!(restore_revision_checked(restore.clone(), Some("stale")).is_err());
    restore_revision_checked(restore, Some(&saved.disk_version)).unwrap();
    assert_eq!(read().facts, proposed.facts);
    let legacy = record_revision(
        Path::new(&path),
        world_entry_target(&id, "Nara"),
        "manual",
        "Notes only",
        "old text",
    )
    .unwrap();
    let result = restore_revision_checked(
        RestoreRevisionRequest {
            project_path: path.clone(),
            revision_id: legacy.id,
            expected_current_content: None,
        },
        Some(&read().disk_version),
    )
    .unwrap()
    .restored_world_entry
    .unwrap();
    assert_eq!(result.notes, "old text");
    assert_eq!(result.facts, proposed.facts);
}

/// Distinguish ordered ties, unknown same-year dates and earlier flashbacks. The old
/// whole-year control remains inclusive even on records with no ordering information.
#[test]
fn ordered_cutoffs_protect_fact_boundaries_and_preserve_year_only_research() {
    let mut fact = claim("first", "accepted", 5, 5);
    let policy = |position| ScenePolicy {
        mode: "scene".into(),
        cutoff: Some(5),
        cutoff_order: position,
        viewpoint_id: None,
    };
    let check = |f: &WorldFact, position| {
        classify_facts(std::slice::from_ref(f), Some(&policy(position)))[0].clone()
    };
    assert!(check(&fact, None).eligible);
    assert_eq!(check(&fact, Some(0)).classification, "unknown_time");
    fact.valid_from_order = Some(1);
    assert_eq!(check(&fact, Some(0)).classification, "future");
    assert!(!check(&fact, Some(1)).eligible);
    fact.valid_to_order = Some(3);
    assert!(check(&fact, Some(1)).eligible && check(&fact, Some(3)).eligible);
    assert_eq!(check(&fact, Some(4)).classification, "expired");
    fact.valid_to_order = Some(0);
    assert!(validate_fact(&fact).is_err());
    fact.valid_to = None;
    assert!(validate_fact(&fact).is_err());
    fact.valid_to_order = None;
    fact.valid_from_order = None;
    fact.valid_from = Some(4);
    assert!(check(&fact, Some(0)).eligible);
    fact.valid_from = None;
    assert!(!check(&fact, Some(0)).eligible);
    assert!(classify_facts(&[fact], None)[0].eligible);
}

/// Two nonoverlapping authorities can coexist on a single year. A tie is a conflict.
#[test]
fn authored_order_refines_overlapping_fact_intervals() {
    let mut old = claim("first", "accepted", 1, 5);
    let mut new = claim("next", "accepted", 5, 10);
    old.valid_to_order = Some(1);
    new.valid_from_order = Some(2);
    assert!(classify_facts(&[old.clone(), new.clone()], None).iter().all(|s| s.eligible));
    let year = ScenePolicy { mode: "scene".into(), cutoff: Some(5), ..Default::default() };
    assert!(classify_facts(&[old.clone(), new.clone()], Some(&year))
        .iter()
        .all(|s| s.classification == "disputed"));
    let ordered = ScenePolicy { cutoff_order: Some(2), ..year };
    let states = classify_facts(&[old.clone(), new.clone()], Some(&ordered));
    assert_eq!(states[0].classification, "expired");
    assert!(states[1].eligible);
    old.valid_to_order = Some(2);
    assert!(classify_facts(&[old, new], None).iter().all(|s| s.classification == "disputed"));
}

/// Event chronology is a project file property. Clearing it must also clear the raw JSON
/// retained for extension preservation, without erasing unrelated author metadata.
#[test]
fn timeline_order_roundtrips_and_clears_without_changing_legacy_event_fields() {
    use super::timeline_events::{
        create_timeline_event, read_timeline_events, update_timeline_event,
    };
    use crate::models::world_store_timeline_events::{
        CreateTimelineEventRequest, UpdateTimelineEventRequest,
    };
    let (_tmp, request, _id) = fixture();
    let path = request.project_path;
    let create = CreateTimelineEventRequest {
        owner: (&project_lifecycle::read_workspace(&path).unwrap()).into(),
        title: "Signal".into(),
        description: String::new(),
        date_mode: "exact".into(),
        year: Some(5),
        time_order: Some(0),
        relative_to_event_id: None,
        tags: vec![],
    };
    create_timeline_event(create.clone()).unwrap();
    let mut event = read_timeline_events(&path).unwrap().remove(0);
    assert_eq!(event.time_order, Some(0));
    let policy = ScenePolicy {
        mode: "scene".into(),
        cutoff: Some(5),
        cutoff_order: Some(0),
        viewpoint_id: None,
    };
    assert!(classify_event(&event, Some(&policy)).eligible);
    event.time_order = Some(1);
    assert!(!classify_event(&event, Some(&policy)).eligible);
    event.time_order = None;
    let file = Path::new(&path).join("timeline/events.jsonl");
    let mut raw: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    raw["extension"] = serde_json::json!("preserve");
    std::fs::write(&file, raw.to_string()).unwrap();
    update_timeline_event(UpdateTimelineEventRequest {
        owner: create.owner.clone(),
        reviewed_event: read_timeline_events(&path).unwrap().remove(0),
        event,
    })
    .unwrap();
    let saved = read_timeline_events(&path).unwrap().remove(0);
    assert_eq!(saved.time_order, None);
    assert!(!classify_event(&saved, Some(&policy)).eligible);
    assert!(std::fs::read_to_string(file).unwrap().contains("preserve"));
    for (mode, order) in [("approximate", 0), ("exact", -1)] {
        assert!(create_timeline_event(CreateTimelineEventRequest {
            date_mode: mode.into(),
            time_order: Some(order),
            ..create.clone()
        })
        .is_err());
    }
}
