//! Real project regressions for reviewed identity changes and the untouched companion files.
use super::*;
use crate::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use crate::services::world_store::{
    create_world_categories::create_world_category,
    create_world_entries::create_world_entry,
    edit_world_entries::{entry_path, facts_path},
    memory_tests::fixture,
};
use std::fs;

/// Capture the exact entered metadata and physical owner from one reviewed version.
fn request(root: &Path, id: &str) -> Request {
    let current = snapshot(root, id).unwrap();
    Request {
        project_path: root.to_string_lossy().into_owned(),
        project_id: current.entry.project_id,
        resolved_root: root.canonicalize().unwrap().to_string_lossy().into_owned(),
        entry_id: id.to_string(),
        expected_disk_version: current.version,
        category: read_world_categories(root).unwrap().remove(0),
        name: "Nara Venn".into(),
        aliases: vec!["Nara".into(), "Captain, East\nGate".into()],
        status: "canon".into(),
        summary: "Crosses the river.".into(),
        collision_review: None,
    }
}

/// Metadata publication must reuse the revision path while leaving exact CRLF and extension bytes alone.
#[test]
fn metadata_edits_keep_companion_bytes_extensions_and_history() {
    let (_tmp, base, id) = fixture();
    let root = Path::new(&base.project_path);
    let path = entry_path(root, &id);
    let notes = path.with_extension("md");
    let facts = facts_path(root, &id);
    let mut raw: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    raw["future"] = json!({"unknown":true});
    fs::write(&path, raw.to_string()).unwrap();
    let prose = "Boat 🛶  \r\n\r\n";
    fs::write(&notes, prose).unwrap();
    let fact = json!({"id":"one","entry_id":id,"predicate":"role","value":"Captain","source":"Notes","status":"proposed","confidence":1.0,"extra":[1,2]});
    let original = format!("\r\n  {fact} \r\n");
    fs::write(&facts, &original).unwrap();
    let mut edit = request(root, &id);
    edit.category = create_world_category(CreateWorldCategoryRequest {
        project_path: base.project_path.clone(),
        name: "Crew".into(),
        plural_name: Some("Crews".into()),
        icon_key: "user".into(),
        accent_color: "#d8a76f".into(),
    })
    .unwrap()
    .category;
    let Outcome::Saved { record } = save(edit.clone()).unwrap() else {
        panic!("No collision expected")
    };
    let reopened = snapshot(root, &id).unwrap();
    assert_eq!(reopened.entry, record.entry);
    assert_eq!(reopened.entry.category_id, edit.category.id);
    assert_eq!(reopened.entry.aliases, edit.aliases);
    assert_eq!(reopened.entry.status, "canon");
    assert_eq!(reopened.entry.summary, edit.summary);
    assert_eq!(reopened.facts[0].status, "proposed");
    assert_eq!(fs::read(&notes).unwrap(), prose.as_bytes());
    assert_eq!(fs::read(&facts).unwrap(), original.as_bytes());
    assert_eq!(serde_json::from_str::<Value>(&reopened.metadata).unwrap()["future"], raw["future"]);
    assert!(fs::read_to_string(root.join("revisions/manifest.jsonl"))
        .unwrap()
        .contains("Edited world entry details"));
    assert!(save(edit).unwrap_err().contains("save_conflict"));
}

/// A failed review cannot affect the previous entry or create an absent companion.
#[test]
fn metadata_validation_keeps_an_absent_facts_file_and_rejects_redirects() {
    let (_tmp, base, id) = fixture();
    let root = Path::new(&base.project_path);
    let facts = facts_path(root, &id);
    fs::remove_file(&facts).unwrap();
    let edit = request(root, &id);
    let before = fs::read(entry_path(root, &id)).unwrap();
    for bad in [
        Request {
            resolved_root: root.parent().unwrap().to_string_lossy().into_owned(),
            ..edit.clone()
        },
        Request { project_id: "foreign".into(), ..edit.clone() },
        Request { aliases: vec!["Ferry".into(), "ferry".into()], ..edit.clone() },
        Request { name: "  ".into(), ..edit.clone() },
        Request { status: "untrusted".into(), ..edit.clone() },
        Request {
            category: WorldCategory { name: "Changed".into(), ..edit.category.clone() },
            ..edit.clone()
        },
    ] {
        assert!(save(bad).is_err());
    }
    assert_eq!(before, fs::read(entry_path(root, &id)).unwrap());
    assert!(matches!(save(edit), Ok(Outcome::Saved { .. })));
    assert!(!facts.exists());
}

/// A structurally valid unassigned entry is repairable. A damaged peer could be hiding
/// a competing label, so its recovery must come before committing a rename.
#[test]
fn metadata_can_reassign_an_orphan_but_cannot_ignore_a_damaged_peer() {
    let (_tmp, base, id) = fixture();
    let root = Path::new(&base.project_path);
    let path = entry_path(root, &id);
    let mut entry = snapshot(root, &id).unwrap().entry;
    entry.category_id.clear();
    fs::write(&path, serde_json::to_vec(&entry).unwrap()).unwrap();
    let edit = request(root, &id);
    let peer = entry_path(root, "entry_unreadable");
    fs::write(&peer, "{").unwrap();
    assert!(save(edit.clone()).is_err());
    assert_eq!(snapshot(root, &id).unwrap().entry, entry);
    fs::remove_file(peer).unwrap();
    let category = edit.category.id.clone();
    assert!(matches!(save(edit), Ok(Outcome::Saved { .. })));
    assert_eq!(snapshot(root, &id).unwrap().entry.category_id, category);
}

/// The warning authorizes these competing owners and this exact draft, never a subsequent edit.
#[test]
fn metadata_collision_review_does_not_authorize_changed_labels_or_drafts() {
    let (_tmp, mut base, id) = fixture();
    base.name = "MARÉ".into();
    let peer = create_world_entry(base.clone()).unwrap().entry;
    let root = Path::new(&base.project_path);
    let mut edit = request(root, &id);
    edit.aliases.push("Maré".into());
    let Outcome::Review { collisions, token } = save(edit.clone()).unwrap() else {
        panic!("Review required")
    };
    assert_eq!(collisions.len(), 1);
    assert_eq!(collisions[0].entry_id, peer.id);
    assert_eq!(snapshot(root, &id).unwrap().version, edit.expected_disk_version);
    edit.collision_review = Some(token);
    assert!(save(Request { summary: "Elsewhere".into(), ..edit.clone() }).is_err());
    create_world_entry(base.clone()).unwrap();
    assert!(save(edit.clone()).is_err());
    edit.collision_review = None;
    let Outcome::Review { collisions, token } = save(edit.clone()).unwrap() else {
        panic!("Review required")
    };
    assert_eq!(collisions.len(), 2);
    edit.collision_review = Some(token);
    assert!(matches!(save(edit), Ok(Outcome::Saved { .. })));
}
