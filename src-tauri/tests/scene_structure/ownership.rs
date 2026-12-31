//! Regression cases for reviewed scene ownership using isolated on-disk projects.
use super::*;
use std::{fs, path::PathBuf};
use storytelling_ai_canvas_lib::services::{
    document_store::scenes::{read_batch, scene_defaults},
    project_store::{atomic_write::SaveTransaction, project_lifecycle::open_project},
};

const STORY: &str = "story-main";
const FIRST: &str = "chapter-1";

/// Begin with a real project and change only its initial Markdown body.
fn fixture(text: &str) -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let root = PathBuf::from(create_project(temp.path(), "Scenes").unwrap().path);
    fs::write(body(&root, FIRST), text).unwrap();
    (temp, root)
}

/// Use the actual on-disk path for outside edits and crash simulations.
fn body(root: &Path, id: &str) -> PathBuf {
    root.join(format!("stories/{STORY}/manuscript/{id}.md"))
}

/// Create an independently owned chapter in the same story.
fn second(root: &Path) -> String {
    create_chapter(CreateChapterRequest {
        project_path: root.to_string_lossy().into_owned(),
        story_id: Some(STORY.into()),
        title: "Second".into(),
        kind: "chapter".into(),
        status: "draft".into(),
    })
    .unwrap()
    .document
    .id
}

/// Keep a private plan and date together so that both resolution and disclosure can be checked.
fn plan(root: &Path, index: usize) {
    let action = json!({"kind":"plan","index":index,"plan":{"year":1420,"title":"Original","notes":"Private"}});
    apply(root, &request(root, action, &[FIRST])).unwrap();
}

/// An identical restored copy must not accept the original preview. A stale request must
/// not complete another project's interrupted save before reporting its identity mismatch.
#[test]
fn approved_scene_cannot_cross_folders_or_recover_foreign_journals() -> Result<(), String> {
    let (temp, root) = fixture("Original");
    let backup = temp.path().join("backup");
    let copy = temp.path().join("copy");
    create_backup(&root, &backup)?;
    restore_backup(&backup, &copy)?;
    open_project(&copy)?;
    let mut req = request(&root, json!({"kind":"create","text":"New"}), &[FIRST]);
    req["resolvedRoot"] = json!(fs::canonicalize(&root).unwrap());
    let preview = review(&root, &req, None)?;
    let token = preview["token"].as_str();
    assert!(review(&copy, &req, token).is_err());
    req["resolvedRoot"] = json!(fs::canonicalize(&copy).unwrap());
    assert!(review(&copy, &req, token).is_err());
    assert_eq!(Chapter::load(&copy, STORY, FIRST)?.body, "Original");
    let (_other, foreign) = fixture("Other");
    req["resolvedRoot"] = json!(fs::canonicalize(&foreign).unwrap());
    let mut tx = SaveTransaction::begin(&foreign)?;
    tx.stage(&body(&foreign, FIRST), Some("Other".into()), "Pending".into())?;
    tx.prepare()?;
    drop(tx);
    assert!(review(&foreign, &req, None).is_err());
    assert!(review(&foreign, &req, token).is_err());
    assert!(foreign.join("revisions/.pending-editor-save").is_file());
    assert_eq!(fs::read_to_string(body(&foreign, FIRST)).unwrap(), "Other");
    Ok(())
}

/// Every reader must see a complete paired title and body after a simulated crash.
#[test]
fn outline_reconciles_every_interrupted_chapter_boundary() -> Result<(), String> {
    for count in 0..=2 {
        let (_temp, r) = fixture("Old");
        let p = body(&r, FIRST);
        let c = Chapter::load(&r, STORY, FIRST)?;
        let id = read_workspace(&r)?.project_id;
        let mut raw: Value = serde_json::from_str(&c.raw).unwrap();
        raw["title"] = json!("New title");
        let mut tx = SaveTransaction::begin(&r)?;
        tx.stage(&p, Some(c.body), "New text".into())?;
        tx.stage(&p.with_extension("json"), Some(c.raw), raw.to_string())?;
        tx.prepare()?;
        drop(tx);
        if count > 0 {
            fs::write(&p, "New text").unwrap();
        }
        if count > 1 {
            fs::write(p.with_extension("json"), raw.to_string()).unwrap();
        }
        let data = read_batch(&r, &id, STORY, &[FIRST.into()], false)?;
        let row = &data["chapters"][0];
        assert_eq!(row["title"], "New title");
        assert_eq!(row["body"], "New text");
        assert_eq!(row["version"], Chapter::load(&r, STORY, FIRST)?.version());
    }
    Ok(())
}

/// A short quotation, a removed twin and a shared heading are not unique evidence.
#[test]
fn uncertain_ownership_yields_no_scene_defaults() -> Result<(), String> {
    for (old, new, save) in [
        ("The gate opened.", "Lecture text quoting 'The gate opened.' and other examples.", false),
        ("Repeated\n---\nRepeated", "Repeated", false),
        ("Chapter: the voyage began.", "Chapter: a trial in the city ended.", true),
    ] {
        let (_temp, r) = fixture(old);
        plan(&r, 0);
        if save {
            save_versioned_document(
                &r,
                STORY,
                FIRST,
                new,
                None,
                "manual",
                "test",
                Some(&Chapter::load(&r, STORY, FIRST)?.version()),
            )?;
        } else {
            fs::write(body(&r, FIRST), new).unwrap();
        }
        let project = read_workspace(&r)?.project_id;
        let c = Chapter::load(&r, STORY, FIRST)?;
        assert_eq!(scene_defaults(&r, &project, STORY, FIRST, &c.version())?, json!([]));
        let snapshot = read_story(&r, &project, STORY)?;
        let record = &snapshot["chapters"][0]["records"][0];
        assert!(record["index"].is_null());
        apply(
            &r,
            &request(&r, json!({"kind":"plan","index":0,"reassign":record["id"]}), &[FIRST]),
        )?;
        assert_eq!(
            scene_defaults(
                &r,
                &project,
                STORY,
                FIRST,
                &Chapter::load(&r, STORY, FIRST)?.version()
            )?[0]["year"],
            1420
        );
    }
    Ok(())
}

/// The original side of a preview follows the same projection as the outline after an outside reorder.
#[test]
fn preview_projects_each_version_with_its_own_text() -> Result<(), String> {
    let (_temp, r) = fixture("One\n---\nTwo");
    plan(&r, 0);
    fs::write(body(&r, FIRST), "Two\n---\nOne").unwrap();
    let p = review(
        &r,
        &request(&r, json!({"kind":"plan","index":0,"plan":{"title":"Other"}}), &[FIRST]),
        None,
    )?;
    assert_eq!(p["changes"][0]["previous"][0]["index"], 1);
    assert_eq!(p["changes"][0]["records"][0]["index"], 1);
    Ok(())
}

/// A move carries nested link extensions and leaves the original surviving gaps untouched.
#[test]
fn moves_and_splits_preserve_untouched_boundaries_and_link_fields() -> Result<(), String> {
    let (_temp, r) = fixture("Alpha\n***\nBravo\r\n\r\n###\nCharlie");
    let b = second(&r);
    let mut raw: Value = serde_json::from_str(&Chapter::load(&r, STORY, FIRST)?.raw).unwrap();
    raw["entity_links"] = json!([{"id":"link","document_id":FIRST,"entry_id":"absent","range_start":0,"range_end":5,"text":"Alpha","extension":{"preserve":true}}]);
    fs::write(body(&r, FIRST).with_extension("json"), raw.to_string()).unwrap();
    let before = Chapter::load(&r, STORY, FIRST)?;
    let change = request(&r, json!({"kind":"move","index":0,"to":0}), &[FIRST, &b]);
    assert_eq!(review(&r, &change, None)?["changes"][0]["after"], "Bravo\r\n\r\n###\nCharlie");
    apply(&r, &change)?;
    open_project(&r)?;
    let after: Value = serde_json::from_str(&Chapter::load(&r, STORY, &b)?.raw).unwrap();
    assert_eq!(after["entity_links"][0]["extension"]["preserve"], true);
    let group = &read_story(&r, &read_workspace(&r)?.project_id, STORY)?["history"][0]["id"];
    apply(&r, &request(&r, json!({"kind":"undo","group":group}), &[FIRST, &b]))?;
    assert_eq!(Chapter::load(&r, STORY, FIRST)?.version(), before.version());
    apply(&r, &request(&r, json!({"kind":"split","index":1,"at":14}), &[FIRST]))?;
    assert!(Chapter::load(&r, STORY, FIRST)?.body.ends_with("o\r\n\r\n###\nCharlie"));
    Ok(())
}

/// Another owner may have been copied outside the app after the outline had already loaded.
#[test]
fn independent_copy_gets_fresh_identity_without_changing_the_original() -> Result<(), String> {
    let (_temp, r) = fixture("Same scene");
    let b = second(&r);
    plan(&r, 0);
    let original = Chapter::load(&r, STORY, FIRST)?;
    let raw: Value = serde_json::from_str(&original.raw).unwrap();
    let mut copied: Value = serde_json::from_str(&Chapter::load(&r, STORY, &b)?.raw).unwrap();
    copied["scene_structure"] = raw["scene_structure"].clone();
    fs::write(body(&r, &b).with_extension("json"), copied.to_string()).unwrap();
    fs::write(body(&r, &b), &original.body).unwrap();
    let edit = request(&r, json!({"kind":"plan","index":0,"plan":{"title":"New"}}), &[FIRST]);
    assert!(review(&r, &edit, None).unwrap_err().contains("Duplicate scene"));
    apply(&r, &request(&r, json!({"kind":"separate"}), &[&b]))?;
    assert_eq!(Chapter::load(&r, STORY, FIRST)?.version(), original.version());
    let repaired = Chapter::load(&r, STORY, &b)?;
    assert_eq!(repaired.body, original.body);
    let new: Value = serde_json::from_str(&repaired.raw).unwrap();
    let previous = &raw["scene_structure"]["records"][0];
    let current = &new["scene_structure"]["records"][0];
    assert_ne!(current["id"], previous["id"]);
    assert_eq!(current["plan"], previous["plan"]);
    assert!(review(&r, &edit, None).is_ok());
    Ok(())
}

/// A punctuation change blocks whole-group reversal while preserving explicit plan recovery.
#[test]
fn inspect_and_recover_a_merged_plan_without_reverting_later_edits() -> Result<(), String> {
    use storytelling_ai_canvas_lib::services::document_store::scene_history::inspect;
    let (_temp, r) = fixture("One\n---\nTwo");
    plan(&r, 1);
    apply(&r, &request(&r, json!({"kind":"merge","index":0}), &[FIRST]))?;
    let workspace = read_workspace(&r)?;
    let history = read_story(&r, &workspace.project_id, STORY)?;
    let row = history["history"].as_array().unwrap().iter().find(|g| g["kind"] == "merge").unwrap();
    let group = row["id"].as_str().unwrap();
    let revised = "One\n\nTwo!";
    save_versioned_document(
        &r,
        STORY,
        FIRST,
        revised,
        None,
        "manual",
        "test",
        Some(&Chapter::load(&r, STORY, FIRST)?.version()),
    )?;
    let undo = request(&r, json!({"kind":"undo","group":group}), &[FIRST]);
    assert!(review(&r, &undo, None).is_err());
    let read =
        || inspect(&r, &workspace.project_id, Path::new(&workspace.resolved_root), STORY, group);
    let snapshot = read()?;
    let archived = &snapshot["plans"][0];
    assert_eq!(archived["plan"]["notes"], "Private");
    assert!(!snapshot.to_string().contains("Two"));
    let recover =
        request(&r, json!({"kind":"recover_plan","group":group,"record":archived["id"]}), &[FIRST]);
    apply(&r, &recover)?;
    let current = Chapter::load(&r, STORY, FIRST)?;
    assert_eq!(current.body, revised);
    let data: Value = serde_json::from_str(&current.raw).unwrap();
    let restored = data["scene_structure"]["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|record| record["plan"]["title"] == "Original")
        .unwrap();
    assert_ne!(restored["id"], archived["id"]);
    assert!(restored["index"].is_null());
    fs::write(r.join(format!("revisions/patches/{group}.scene.json")), "{}").unwrap();
    assert!(read().is_err());
    Ok(())
}

/// An existing ID alone does not prove project ownership or resolve ambiguous participants.
#[test]
fn reject_foreign_duplicate_and_ambiguous_plan_references() -> Result<(), String> {
    let (_temp, r) = fixture("First");
    let dir = r.join("world/entries");
    fs::create_dir_all(&dir).unwrap();
    let mut entry = json!({"id":"actor","project_id":"foreign","category_id":"characters","name":"Actor","aliases":[],"status":"draft","summary":"","notes_path":"world/entries/actor.md","pinned":false});
    let preview = |value: Value| {
        review(&r, &request(&r, json!({"kind":"plan","index":0,"plan":value}), &[FIRST]), None)
    };
    fs::write(dir.join("actor.json"), entry.to_string()).unwrap();
    assert!(preview(json!({"pov":"actor"})).is_err());
    entry["project_id"] = json!(read_workspace(&r)?.project_id);
    fs::write(dir.join("actor.json"), entry.to_string()).unwrap();
    assert!(preview(json!({"participants":["actor","actor"]})).is_err());
    assert!(preview(json!({"pov":"actor","participants":["actor"]})).is_ok());
    fs::write(dir.join("copy.json"), entry.to_string()).unwrap();
    assert!(preview(json!({"location":"actor"})).is_err());
    Ok(())
}

/// A verified legacy file can provide the counts needed for a subsequent local edit.
#[test]
fn ordinary_save_preserves_an_untouched_legacy_scene() -> Result<(), String> {
    let (_temp, r) = fixture("One\n---\nTwo");
    plan(&r, 1);
    let mut raw: Value = serde_json::from_str(&Chapter::load(&r, STORY, FIRST)?.raw).unwrap();
    let original = raw["scene_structure"]["records"][0].as_object_mut().unwrap();
    original.remove("occurrences");
    original.remove("unique_edges");
    fs::write(body(&r, FIRST).with_extension("json"), raw.to_string()).unwrap();
    save_versioned_document(
        &r,
        STORY,
        FIRST,
        "Different\n---\nTwo",
        None,
        "manual",
        "test",
        Some(&Chapter::load(&r, STORY, FIRST)?.version()),
    )?;
    let version = Chapter::load(&r, STORY, FIRST)?.version();
    let choices = scene_defaults(&r, &read_workspace(&r)?.project_id, STORY, FIRST, &version)?;
    assert_eq!(choices[0]["index"], 1);
    assert_eq!(choices[0]["year"], 1420);
    Ok(())
}

/// Check the registered renderer boundary as well as the service. A pending write in the
/// correct project remains byte-identical until a fresh consistent read asks for recovery.
#[test]
fn stale_approval_does_not_recover_a_same_project_journal() -> Result<(), String> {
    use storytelling_ai_canvas_lib::cmd::scenes::review_scene_change;
    let (_temp, r) = fixture("Original");
    let path = r.to_string_lossy().into_owned();
    let mut edit = request(&r, json!({"kind":"create","text":"New"}), &[FIRST]);
    assert!(tauri::async_runtime::block_on(review_scene_change(path.clone(), edit.clone(), None))
        .is_err());
    edit["resolvedRoot"] = json!(fs::canonicalize(&r).unwrap());
    let preview =
        tauri::async_runtime::block_on(review_scene_change(path.clone(), edit.clone(), None))?;
    let mut tx = SaveTransaction::begin(&r)?;
    tx.stage(&body(&r, FIRST), Some("Original".into()), "Pending".into())?;
    tx.prepare()?;
    drop(tx);
    let journal = r.join("revisions/.pending-editor-save");
    let bytes = fs::read(&journal).unwrap();
    let result = tauri::async_runtime::block_on(review_scene_change(
        path,
        edit.clone(),
        Some(preview["token"].as_str().unwrap().into()),
    ));
    assert!(result.unwrap_err().contains("save_conflict"));
    assert_eq!(fs::read(&journal).unwrap(), bytes);
    assert_eq!(fs::read_to_string(body(&r, FIRST)).unwrap(), "Original");
    let view = read_batch(&r, edit["project"].as_str().unwrap(), STORY, &[FIRST.into()], false)?;
    assert_eq!(view["chapters"][0]["body"], "Pending");
    assert!(!journal.exists());
    Ok(())
}

/// Undo after an intervening save restores words, but only reviewed repair may restore attribution.
#[test]
fn repair_requires_unique_original_prose_and_a_current_approval() -> Result<(), String> {
    let original = "One\r\n\r\n---\r\n\r\nShe left by boat.";
    let (_temp, r) = fixture(original);
    plan(&r, 1);
    let project = read_workspace(&r)?.project_id;
    let id = read_story(&r, &project, STORY)?["chapters"][0]["records"][0]["id"].clone();
    let repair = || request(&r, json!({"kind":"plan","repair":id}), &[FIRST]);
    let save = |text: &str| -> Result<(), String> {
        save_versioned_document(
            &r,
            STORY,
            FIRST,
            text,
            None,
            "manual",
            "test",
            Some(&Chapter::load(&r, STORY, FIRST)?.version()),
        )?;
        Ok(())
    };
    save(&format!("{original}compass"))?;
    assert!(review(&r, &repair(), None).is_err());
    save(original)?;
    let old = repair();
    let preview = review(&r, &old, None)?;
    assert_eq!(preview["changes"][0]["records"][0]["index"], 1);
    save(&format!("{original}\r\n\r\n---\r\n\r\nShe left by boat."))?;
    assert!(review(&r, &old, preview["token"].as_str()).is_err());
    assert!(review(&r, &repair(), None).is_err());
    save(original)?;
    apply(&r, &repair())?;
    let result = read_story(&r, &project, STORY)?;
    let rec = &result["chapters"][0]["records"][0];
    assert_eq!(rec["id"], id);
    assert_eq!(rec["index"], 1);
    assert_eq!(rec["plan"]["year"], 1420);
    assert_eq!(Chapter::load(&r, STORY, FIRST)?.body, original);
    assert!(review(&r, &repair(), None).is_err());
    Ok(())
}
