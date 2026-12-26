//! Real files exercise the editor's version guard, journal reconciliation and revision attribution.
use std::fs;
use std::path::Path;
use storytelling_ai_canvas_lib::services::project_store::{
    atomic_write::SaveTransaction,
    project_lifecycle::{self as projects, save_versioned_document},
};

/// A concurrent disk edit or missing prior file cannot become a blank previous revision.
#[test]
fn manuscript_version_guards_both_body_and_title_before_writing() {
    let temp = tempfile::tempdir().unwrap();
    let project = projects::create_project(temp.path(), "Guard").unwrap();
    let root = Path::new(&project.path);
    let opened = projects::read_document(root, "story-main", "chapter-1").unwrap();
    let expected = opened.disk_version.as_deref().unwrap();
    let save = || {
        save_versioned_document(
            root,
            "story-main",
            "chapter-1",
            &opened.content,
            Some("Renamed"),
            "ai_assisted",
            "Accepted rewrite",
            Some(expected),
        )
    };
    let saved = save().unwrap();
    assert_ne!(saved.disk_version, opened.disk_version);
    assert!(save().unwrap_err().contains("save_conflict"));
    let path = root.join("stories/story-main/manuscript/chapter-1.md");
    fs::write(&path, "External").unwrap();
    assert!(save_versioned_document(
        root,
        "story-main",
        "chapter-1",
        "AI draft",
        None,
        "manual",
        "Author",
        saved.disk_version.as_deref()
    )
    .unwrap_err()
    .contains("save_conflict"));
    assert_eq!(fs::read_to_string(&path).unwrap(), "External");
    fs::remove_file(&path).unwrap();
    assert!(projects::save_document(root, "story-main", "chapter-1", "new").is_err());
    assert!(!path.exists());
    let revisions = fs::read_to_string(root.join("revisions/manifest.jsonl")).unwrap();
    assert_eq!(revisions.lines().count(), 1);
    assert!(revisions.contains("ai_assisted"));
}

/// Two editor windows can observe the same baseline. Only the first writer may consume it.
#[test]
fn simultaneous_document_saves_cannot_publish_two_revisions_of_one_baseline() {
    let temp = tempfile::tempdir().unwrap();
    let project = projects::create_project(temp.path(), "Concurrent").unwrap();
    let root = Path::new(&project.path);
    let opened = projects::read_document(root, "story-main", "chapter-1").unwrap();
    let barrier = std::sync::Barrier::new(2);
    let write = |text: &str| {
        barrier.wait();
        save_versioned_document(
            root,
            "story-main",
            "chapter-1",
            text,
            None,
            "ai_assisted",
            "Reviewed",
            opened.disk_version.as_deref(),
        )
    };
    let (first, second) = std::thread::scope(|scope| {
        let first = scope.spawn(|| write("First version"));
        let second = scope.spawn(|| write("Second version"));
        (first.join().unwrap(), second.join().unwrap())
    });
    let (winner, conflict) = match (first, second) {
        (Ok(saved), Err(error)) | (Err(error), Ok(saved)) => (saved, error),
        _ => panic!("Expected one committed save and one conflict"),
    };
    assert!(conflict.contains("save_conflict"));
    assert_eq!(projects::read_document(root, "story-main", "chapter-1").unwrap(), winner);
    assert_eq!(
        fs::read_to_string(root.join("revisions/manifest.jsonl")).unwrap().lines().count(),
        1
    );
}

/// Simulate process loss at every file boundary after the durable journal precedes publication.
#[test]
fn reopening_recovers_the_whole_recorded_set_exactly_once() {
    for stop in 0..=5 {
        let temp = tempfile::tempdir().unwrap();
        let project = projects::create_project(temp.path(), "Interrupted").unwrap();
        let root = Path::new(&project.path);
        let writes = [
            ("world/entries/entry-a.md", "Approved"),
            ("world/entries/entry-a.json", "{\"name\":\"Approved\"}"),
            ("world/entries/entry-a.facts.jsonl", "{\"fact\":\"a\"}\n"),
            ("revisions/patches/rev_1.md", "Before"),
            ("revisions/manifest.jsonl", "{\"id\":\"rev_1\",\"source\":\"ai_assisted\"}\n"),
        ];
        let mut tx = SaveTransaction::begin(root).unwrap();
        for (relative, after) in writes {
            let path = root.join(relative);
            let previous = fs::read_to_string(&path).ok();
            tx.stage(&path, previous, after.to_owned()).unwrap();
        }
        tx.prepare().unwrap();
        // A stopped process may have replaced any prefix of the prepared files.
        for (relative, after) in writes.iter().take(stop) {
            fs::write(root.join(relative), after).unwrap();
        }
        drop(tx);
        projects::open_project(root).unwrap();
        projects::open_project(root).unwrap();
        for (relative, after) in writes {
            assert_eq!(fs::read_to_string(root.join(relative)).unwrap(), after);
        }
    }
}

/// A divergence after interruption leaves both versions available for an explicit decision.
#[test]
fn recovery_aborts_before_replacing_any_file_when_one_version_diverges() {
    let temp = tempfile::tempdir().unwrap();
    let project = projects::create_project(temp.path(), "Interrupted conflict").unwrap();
    let root = Path::new(&project.path);
    let chapter = root.join("stories/story-main/manuscript/chapter-1.md");
    let metadata = chapter.with_extension("json");
    let mut tx = SaveTransaction::begin(root).unwrap();
    let before = fs::read_to_string(&chapter).unwrap();
    tx.stage(&chapter, Some(before.clone()), "Proposed".into()).unwrap();
    tx.stage(&metadata, Some(fs::read_to_string(&metadata).unwrap()), "{}".into()).unwrap();
    tx.prepare().unwrap();
    drop(tx);
    fs::write(&metadata, "External version").unwrap();
    assert!(projects::open_project(root).unwrap_err().contains("save_conflict"));
    assert_eq!(fs::read_to_string(&chapter).unwrap(), before);
    assert_eq!(fs::read_to_string(&metadata).unwrap(), "External version");
}

/// World entry metadata, notes and facts share the guard, including direct legacy acceptance.
#[test]
fn world_proposals_reject_external_fact_changes_and_missing_notes() {
    use storytelling_ai_canvas_lib::models::{
        world_store_create_world_categories::CreateWorldCategoryRequest,
        world_store_create_world_entries::CreateWorldEntryRequest,
        world_store_edit_world_entries::{
            ApplyWorldEntryEditProposalRequest, WorldEntryEditProposalRequest,
        },
    };
    use storytelling_ai_canvas_lib::services::world_store::{
        create_world_categories::create_world_category,
        create_world_entries::create_world_entry,
        edit_world_entries::{accept_world_entry_edit_proposal, propose_world_entry_edit},
    };
    let temp = tempfile::tempdir().unwrap();
    let project = projects::create_project(temp.path(), "World guard").unwrap();
    let root = Path::new(&project.path);
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Place".into(),
        plural_name: None,
        icon_key: "map".into(),
        accent_color: "gold".into(),
    })
    .unwrap()
    .category;
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id,
        name: "Quay".into(),
        status: "draft".into(),
        summary: "".into(),
    })
    .unwrap()
    .entry;
    let proposal_request = WorldEntryEditProposalRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        instruction: "One tide".into(),
        draft: None,
    };
    let proposal = propose_world_entry_edit(proposal_request.clone()).unwrap().proposal;
    fs::write(root.join(format!("world/entries/{}.facts.jsonl", entry.id)), "\n").unwrap();
    let accepted = accept_world_entry_edit_proposal(ApplyWorldEntryEditProposalRequest {
        proposal,
        project_path: project.path.clone(),
    });
    assert!(accepted.unwrap_err().contains("save_conflict"));
    fs::remove_file(root.join(entry.notes_path)).unwrap();
    assert!(propose_world_entry_edit(proposal_request).is_err());
}
