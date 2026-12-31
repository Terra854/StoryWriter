//! Synthetic project probes for private planning ownership, recovery and graph integrity.
use super::*;
use serde_json::{json, Value};
use tempfile::TempDir;

/// Use the real project initializer so legacy layout and format checks are exercised.
fn book() -> (TempDir, Owner) {
    use crate::services::project_store::{
        manifest_repository::read_manifest, project_lifecycle::create_project,
    };
    let temp = tempfile::tempdir().unwrap();
    let root = PathBuf::from(create_project(temp.path(), "Planning").unwrap().path);
    let owner = Owner {
        project_id: read_manifest(&root).unwrap().id,
        resolved_root: root.canonicalize().unwrap(),
        project_path: root,
    };
    (temp, owner)
}

/// Exercise the same full-document mutation shape the renderer submits.
fn write(owner: &Owner, version: &str, data: Value) -> Result<Snapshot, String> {
    save(Update {
        owner: owner.clone(),
        version: version.into(),
        data: serde_json::from_value(data).unwrap(),
    })
}

/// A pair of beats can refer to one another thematically without a circular prerequisite.
fn plan() -> Value {
    json!({"overviews":[{"story_id":"story-main","themes":"Private theme","conflict":"","stakes":"","ending":"","alternatives":""}],
        "tracks":[{"id":"plot","story_id":"story-main","story_ids":[],"kind":"plot","title":"Mystery",
        "intent":"A private plan","state":"open","character_id":null,"parent_id":null,"beats":[
        {"id":"setup","title":"Lost","role":"setup","notes":"","state":"observed","scenes":[],"requires":[],"related":["answer"]},
        {"id":"answer","title":"Found","role":"payoff","notes":"","state":"planned","scenes":[],"requires":["setup"],"related":["setup"]}]}],
        "series":[{"id":"series","title":"A book","story_ids":["story-main"],"disclosures":[]}]})
}

/// Both existing outline shapes are outside the planning write set, even on first save.
#[test]
fn absence_is_read_only_and_two_writers_compare_exact_bytes() {
    let (_temp, owner) = book();
    let path = owner.project_path.join(FILE);
    let outline = owner.project_path.join("stories/story-main/outline.json");
    let old = fs::read(&outline).unwrap();
    let initial = load(owner.clone()).unwrap();
    assert!(!path.exists());
    assert!(initial.data.tracks.is_empty());
    let first = write(&owner, &initial.version, plan()).unwrap();
    assert_eq!(serde_json::to_value(load(owner.clone()).unwrap().data).unwrap(), plan());
    assert_eq!(fs::read(&outline).unwrap(), old);
    assert!(write(&owner, &initial.version, plan()).unwrap_err().starts_with("save_conflict:"));
    let outside = format!("{}\n", fs::read_to_string(&path).unwrap());
    fs::write(&path, &outside).unwrap();
    assert!(write(&owner, &first.version, plan()).unwrap_err().starts_with("save_conflict:"));
    assert_eq!(fs::read_to_string(&path).unwrap(), outside);
}

/// Unsupported, foreign or malformed content is preserved even if the caller knows its hash.
#[test]
fn broken_files_and_foreign_owners_fail_closed() {
    let (_temp, owner) = book();
    let path = owner.project_path.join(FILE);
    for raw in [
        "{".to_string(),
        json!({"schema":2, "project_id":owner.project_id,"data":plan()}).to_string(),
        json!({"schema":1, "project_id":"foreign","data":plan()}).to_string(),
        json!({"schema":1, "project_id":owner.project_id,"data":plan(),"new_field":1}).to_string(),
    ] {
        fs::write(&path, &raw).unwrap();
        assert!(load(owner.clone()).is_err());
        assert!(write(&owner, &disk_version(&[Some(&raw)]), plan()).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), raw);
    }
    fs::File::create(&path).unwrap().set_len(MAX_BYTES + 1).unwrap();
    assert!(load(owner.clone()).is_err());
    fs::remove_file(&path).unwrap();
    let mut wrong = owner.clone();
    wrong.project_id = "foreign".into();
    assert!(load(wrong.clone()).is_err());
    assert!(write(&wrong, &disk_version(&[None]), plan()).is_err());
    wrong = owner.clone();
    wrong.resolved_root = owner.project_path.join("other");
    assert!(load(wrong.clone()).is_err());
    assert!(write(&wrong, &disk_version(&[None]), plan()).is_err());
    assert!(!path.exists());
}

/// A prepared change must be replayed before another reviewer can replace it.
#[test]
fn interrupted_save_recovers_and_backup_restores_to_another_folder() {
    use crate::services::project_store::backup::{create_backup, restore_backup};
    let (temp, mut owner) = book();
    let path = owner.project_path.join(FILE);
    let initial = load(owner.clone()).unwrap();
    let first = write(&owner, &initial.version, plan()).unwrap();
    let original = fs::read_to_string(&path).unwrap();
    let updated = original.replace("Private theme", "Replayed theme");
    {
        let mut tx = SaveTransaction::begin_review(
            &owner.project_path,
            &owner.project_id,
            &owner.resolved_root,
        )
        .unwrap();
        tx.stage(&path, Some(original), updated.clone()).unwrap();
        tx.prepare().unwrap();
    }
    assert!(write(&owner, &first.version, plan()).is_err());
    let replayed = load(owner.clone()).unwrap();
    assert_eq!(replayed.data.overviews[0].themes, "Replayed theme");
    fs::write(owner.project_path.join("planning.old.json"), "excluded").unwrap();
    let backup = temp.path().join("Backup");
    create_backup(&owner.project_path, &backup).unwrap();
    fs::rename(&owner.project_path, temp.path().join("Original")).unwrap();
    owner.project_path = temp.path().join("Restored");
    restore_backup(&backup, &owner.project_path).unwrap();
    owner.resolved_root = owner.project_path.canonicalize().unwrap();
    assert_eq!(fs::read_to_string(owner.project_path.join(FILE)).unwrap(), updated);
    assert!(!owner.project_path.join("planning.old.json").exists());
    assert_eq!(load(owner).unwrap().version, replayed.version);
}

/// Invalid graph edits and foreign source keys leave every sibling record unchanged.
#[test]
fn invalid_graphs_and_new_missing_sources_do_not_publish_partial_data() {
    let (_temp, owner) = book();
    let initial = load(owner.clone()).unwrap();
    let first = write(&owner, &initial.version, plan()).unwrap();
    for (pointer, replacement) in [
        ("/tracks/0/beats/0/requires", json!(["answer"])),
        ("/tracks/0/beats/1/related", json!(["missing"])),
        ("/tracks/0/beats/1/id", json!("series")),
        ("/tracks/0/parent_id", json!("plot")),
        ("/tracks/0/character_id", json!("missing")),
        ("/tracks/0/story_ids", json!(["missing"])),
        ("/tracks/0/title", json!("x".repeat(201))),
        ("/tracks/0/intent", json!("x".repeat(16_001))),
        ("/tracks/0/state", json!("unreviewed")),
        ("/series/0/story_ids", json!(["story-main", "story-main"])),
        ("/series/0/story_ids", json!(["../foreign"])),
        (
            "/tracks/0/beats/0/scenes",
            json!([{"story_id":"story-main","chapter_id":"chapter-1","scene_id":"missing","label":"Old"}]),
        ),
    ] {
        let mut invalid = plan();
        *invalid.pointer_mut(pointer).unwrap() = replacement;
        assert!(write(&owner, &first.version, invalid).is_err(), "{pointer}");
    }
    assert_eq!(load(owner).unwrap().version, first.version);
}

/// A moved or removed source remains visible. It cannot be attached elsewhere by copying its key.
#[test]
fn retained_dangling_evidence_is_repairable_without_reauthorizing_it() {
    let (_temp, owner) = book();
    let mut data = plan();
    let link = json!({"story_id":"story-main","chapter_id":"chapter-1","scene_id":"lost","label":"Evidence"});
    data["tracks"][0]["beats"][0]["scenes"] = json!([link]);
    data["series"][0]["disclosures"] = json!([{"id":"reveal","at":link,"text":"A deliberate release","entry_id":null,"fact_id":null}]);
    fs::write(
        owner.project_path.join(FILE),
        json!({"schema":1,"project_id":owner.project_id,"data":data}).to_string(),
    )
    .unwrap();
    let loaded = load(owner.clone()).unwrap();
    data["tracks"][0]["title"] = json!("Private decision");
    let saved = write(&owner, &loaded.version, data.clone()).unwrap();
    data["tracks"][0]["beats"][1]["scenes"] = json!([link]);
    assert!(write(&owner, &saved.version, data.clone()).is_err());
    data["tracks"][0]["beats"][1]["scenes"] = json!([]);
    data["series"][0]["disclosures"][0]["text"] = json!("New release");
    assert!(write(&owner, &saved.version, data.clone()).is_err());
    data["tracks"][0]["beats"][0]["scenes"] = json!([]);
    data["series"][0]["disclosures"] = json!([]);
    write(&owner, &saved.version, data).unwrap();
}

/// No journal may be stranded when an author can read a plan but cannot replace it.
#[test]
fn read_only_plan_remains_openable_without_preparing_a_save() {
    let (_temp, owner) = book();
    let initial = load(owner.clone()).unwrap();
    let first = write(&owner, &initial.version, plan()).unwrap();
    let path = owner.project_path.join(FILE);
    let original = fs::metadata(&path).unwrap().permissions();
    let mut protected = original.clone();
    protected.set_readonly(true);
    fs::set_permissions(&path, protected).unwrap();
    let opened = load(owner.clone());
    let result = write(&owner, &first.version, plan());
    fs::set_permissions(&path, original).unwrap();
    assert_eq!(opened.unwrap().version, first.version);
    assert!(result.unwrap_err().contains("read-only"));
    assert!(!owner.project_path.join("revisions/.pending-editor-save").exists());
}

/// Use the real scene preview and commit to attach a release to written prose.
fn written_link(owner: &Owner) -> Value {
    use crate::services::document_store::{scene_history::review, scenes::Chapter};
    let root = &owner.project_path;
    fs::write(root.join("stories/story-main/manuscript/chapter-1.md"), "Private manuscript")
        .unwrap();
    let version = Chapter::load(root, "story-main", "chapter-1").unwrap().version();
    let request = json!({"project":owner.project_id, "resolvedRoot":owner.resolved_root,
        "story":"story-main","guards":[{"id":"chapter-1","version":version}],
        "action":{"kind":"plan","index":0,"plan":{"title":"A private scene"}}});
    let preview = review(root, &request, None).unwrap();
    review(root, &request, preview["token"].as_str()).unwrap();
    let raw: Value = serde_json::from_slice(
        &fs::read(root.join("stories/story-main/manuscript/chapter-1.json")).unwrap(),
    )
    .unwrap();
    json!({"story_id":"story-main","chapter_id":"chapter-1",
        "scene_id":raw["scene_structure"]["records"][0]["id"],"label":"Private caption"})
}

/// Advice can only bind to one exact release. Source changes invalidate the prior approval
/// independently of whether the new version still supplies eligible evidence.
#[test]
fn advice_rechecks_written_scene_and_qualified_fact_without_releasing_private_fields() {
    let (_temp, owner) = book();
    let link = written_link(&owner);
    let entries = owner.project_path.join("world/entries");
    fs::create_dir_all(&entries).unwrap();
    fs::write(
        entries.join("author.json"),
        json!({"id":"author","project_id":owner.project_id,
        "category_id":"people","name":"Secret name","aliases":[],"status":"draft","summary":"",
        "notes_path":"world/entries/author.md","pinned":false})
        .to_string(),
    )
    .unwrap();
    fs::write(entries.join("author.md"), "Secret world notes").unwrap();
    let facts = entries.join("author.facts.jsonl");
    let mut fact = json!({"id":"claim","entry_id":"author","predicate":"identity","value":"Secret value",
        "source":"Notes","status":"accepted","confidence":1.0});
    fs::write(&facts, fact.to_string()).unwrap();
    let mut data = plan();
    data["tracks"][0]["character_id"] = json!("author");
    data["tracks"][0]["beats"][0]["scenes"] = json!([link]);
    data["series"][0]["disclosures"] = json!([{"id":"release","at":link,"text":"Reader text","entry_id":"author","fact_id":"claim"}]);
    let initial = load(owner.clone()).unwrap();
    let saved = write(&owner, &initial.version, data.clone()).unwrap();
    let check = |value: &str| verify_disclosure(owner.clone(), &saved.version, value);
    for value in ["Private theme", "Private caption", "Secret value", "Reader", "Reader text "] {
        assert!(check(value).is_err());
    }
    assert!(verify_disclosure(owner.clone(), &initial.version, "Reader text").is_err());
    let first = check("Reader text").unwrap();
    assert_eq!(first, check("Reader text").unwrap());
    let chapter = owner.project_path.join("stories/story-main/manuscript/chapter-1.json");
    let mut raw: Value = serde_json::from_slice(&fs::read(&chapter).unwrap()).unwrap();
    raw["title"] = json!("Renamed");
    fs::write(&chapter, raw.to_string()).unwrap();
    let second = check("Reader text").unwrap();
    assert_ne!(first, second);
    fact["value"] = json!("Updated");
    fs::write(&facts, fact.to_string()).unwrap();
    assert_ne!(second, check("Reader text").unwrap());
    fact["status"] = json!("proposed");
    fs::write(&facts, fact.to_string()).unwrap();
    assert!(check("Reader text").is_err());
    fact["status"] = json!("accepted");
    fs::write(&facts, fact.to_string()).unwrap();
    let mut duplicate = data["series"][0]["disclosures"][0].clone();
    duplicate["id"] = json!("duplicate");
    data["series"][0]["disclosures"].as_array_mut().unwrap().push(duplicate);
    let repeated = write(&owner, &saved.version, data).unwrap();
    assert!(verify_disclosure(owner, &repeated.version, "Reader text")
        .unwrap_err()
        .contains("More than one"));
}
