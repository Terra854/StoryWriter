//! Exercise deletion, recovery and no-clobber restoration using only disposable projects.
use serde_json::json;
use std::{fs, path::Path};
use storytelling_ai_canvas_lib::services::{
    document_store::{
        create_chapters::create_chapter, create_stories::create_story,
        delete_documents::delete_document, delete_stories::delete_story, retired::is_retired,
        trash,
    },
    project_store::project_lifecycle::{
        create_project, open_project, read_workspace, save_document,
    },
    world_store::{
        create_world_categories::create_world_category, create_world_entries::create_world_entry,
        delete_world_entries::delete_world_entry,
    },
};

/// A synthetic second chapter with saved bytes absent from its previous revision.
fn chapter() -> (tempfile::TempDir, String, String) {
    let dir = tempfile::tempdir().unwrap();
    let root = create_project(dir.path(), "Trash checks").unwrap().path;
    let id = new_chapter(&root);
    save_document(&root, "story-main", &id, "🌊 latest\r\n").unwrap();
    (dir, root, id)
}

/// Reuse a display name to exercise the retired owner ledger.
fn new_chapter(root: &str) -> String {
    create_chapter(
        serde_json::from_value(json!({"project_path":root,"story_id":"story-main",
        "title":"Arrival","kind":"chapter","status":"draft"}))
        .unwrap(),
    )
    .unwrap()
    .document
    .id
}

/// Delete through the existing service boundary so tab repair and identity retirement run together.
fn remove(root: &str, id: &str) -> Result<(), String> {
    delete_document(
        serde_json::from_value(
            json!({"project_path":root,"story_id":"story-main","document_id":id}),
        )
        .unwrap(),
    )
    .map(|_| ())
}

/// Restoring a specific previous owner must neither overwrite its replacement nor inherit its history.
#[test]
fn chapter_survives_restart_and_restores_only_to_free_verified_paths() {
    let (_dir, root, id) = chapter();
    let path = Path::new(&root);
    let body = path.join(format!("stories/story-main/manuscript/{id}.md"));
    remove(&root, &id).unwrap();
    open_project(path).unwrap();
    let entry = trash::list(path).unwrap().remove(0);
    assert!(is_retired(path, "manuscript", Some("story-main"), &id).unwrap());
    assert_ne!(new_chapter(&root), id);
    fs::write(&body, "orphan").unwrap();
    assert!(trash::restore(path, &entry.id).unwrap_err().contains("occupied"));
    assert_eq!(fs::read_to_string(&body).unwrap(), "orphan");
    fs::remove_file(&body).unwrap();
    let restored = trash::restore(path, &entry.id).unwrap();
    assert_eq!(fs::read_to_string(&body).unwrap(), "🌊 latest\r\n");
    assert!(restored.documents.iter().any(|doc| doc.id == id));
    assert!(trash::list(path).unwrap().is_empty());
    assert!(trash::restore(path, &entry.id).is_err());
}

/// Simulate a Windows editor holding just the second file open without delete sharing.
#[cfg(windows)]
#[test]
fn sharing_violation_cannot_remove_the_latest_saved_words() {
    use std::os::windows::fs::OpenOptionsExt;
    let (_dir, root, id) = chapter();
    let metadata = Path::new(&root).join(format!("stories/story-main/manuscript/{id}.json"));
    let guard = fs::OpenOptions::new().read(true).share_mode(3).open(&metadata).unwrap();
    assert!(remove(&root, &id).is_err());
    drop(guard);
    open_project(&root).unwrap();
    assert_eq!(fs::read_to_string(metadata.with_extension("md")).unwrap(), "🌊 latest\r\n");
    assert!(read_workspace(&root).unwrap().documents.iter().any(|doc| doc.id == id));
}

/// A one-byte mutation or a forged path invalidates the archive before any source is published.
#[test]
fn invalid_archive_and_unsafe_ids_never_publish() {
    let (_dir, root, id) = chapter();
    let path = Path::new(&root);
    remove(&root, &id).unwrap();
    let item = trash::list(path).unwrap().remove(0);
    let blob = path.join("trash").join(&item.id).join("0.bin");
    let mut bytes = fs::read(&blob).unwrap();
    bytes[0] ^= 1;
    fs::write(blob, bytes).unwrap();
    assert!(trash::restore(path, &item.id).is_err());
    assert!(trash::restore(path, "..").is_err());
    assert!(!path.join(format!("stories/story-main/manuscript/{id}.md")).exists());
}

/// A complete story includes its outline, sibling files and all chapters.
#[test]
fn whole_story_recovers_its_exact_tree_and_keeps_reused_names_distinct() {
    let (_dir, root, id) = chapter();
    let path = Path::new(&root);
    let story = path.join("stories/story-main");
    fs::write(story.join("outline.json"), "[1,2,3]\n").unwrap();
    fs::write(story.join("notes.txt"), [0u8, 255, 1]).unwrap();
    delete_story(
        serde_json::from_value(json!({"project_path":root,"story_id":"story-main"})).unwrap(),
    )
    .unwrap();
    assert!(!story.exists());
    let replacement = create_story(
        serde_json::from_value(
            json!({"project_path":root,"name":"Main","kind":"novel","status":"draft","logline":""}),
        )
        .unwrap(),
    )
    .unwrap();
    assert_ne!(replacement.story.id, "story-main");
    let item = trash::list(path).unwrap().remove(0);
    fs::create_dir(&story).unwrap();
    assert!(trash::restore(path, &item.id).unwrap_err().contains("occupied"));
    fs::remove_dir(&story).unwrap();
    trash::restore(path, &item.id).unwrap();
    assert_eq!(fs::read(story.join("notes.txt")).unwrap(), [0, 255, 1]);
    assert_eq!(fs::read_to_string(story.join("outline.json")).unwrap(), "[1,2,3]\n");
    assert_eq!(
        fs::read_to_string(story.join(format!("manuscript/{id}.md"))).unwrap(),
        "🌊 latest\r\n"
    );
}

/// Restore note, metadata and every fact, preserving even unknown author fields verbatim.
#[test]
fn world_entry_recovers_all_three_files() {
    let (_dir, root, _) = chapter();
    let path = Path::new(&root);
    let category=create_world_category(serde_json::from_value(json!({
        "project_path":root,"name":"Record","plural_name":"Records","icon_key":"user","accent_color":"#123456"
    })).unwrap()).unwrap().category;
    let create = || {
        create_world_entry(serde_json::from_value(json!({
        "project_path":root,"category_id":category.id,"name":"Ledger","status":"draft","summary":"A record."
    })).unwrap()).unwrap().entry
    };
    let entry = create();
    let base = path.join("world/entries").join(&entry.id);
    fs::write(base.with_extension("md"), "Latest record.").unwrap();
    fs::write(base.with_extension("facts.jsonl"), "{\"unknown\":123}\n").unwrap();
    let parts = ["md", "json", "facts.jsonl"].map(|ext| base.with_extension(ext));
    let originals = parts.each_ref().map(|file| fs::read(file).unwrap());
    delete_world_entry(
        serde_json::from_value(json!({"project_path":root,"entry_id":entry.id})).unwrap(),
    )
    .unwrap();
    assert_ne!(create().id, entry.id);
    let item = trash::list(path).unwrap().remove(0);
    trash::restore(path, &item.id).unwrap();
    assert_eq!(parts.each_ref().map(|file| fs::read(file).unwrap()), originals);
}

/// A surviving open chapter must be reused, even when it also happens to be first in the tree.
#[test]
fn removing_active_chapter_keeps_each_surviving_tab_once() {
    let (_dir, root, id) = chapter();
    let path = Path::new(&root);
    let session = json!({
        "tabs_initialized":true,
        "active_tab_id":format!("story-main:{id}"),
        "open_tabs":[
            {"story_id":"story-main","document_id":id},
            {"story_id":"story-main","document_id":"chapter-1"}
        ]
    });
    fs::write(path.join("workspace-state.json"), serde_json::to_vec(&session).unwrap()).unwrap();
    remove(&root, &id).unwrap();
    let after: serde_json::Value =
        serde_json::from_slice(&fs::read(path.join("workspace-state.json")).unwrap()).unwrap();
    assert_eq!(after["open_tabs"].as_array().unwrap().len(), 1);
    assert_eq!(after["active_tab_id"], "story-main:chapter-1");
    let archive = trash::list(path).unwrap().remove(0);
    trash::restore(path, &archive.id).unwrap();
    let restored: serde_json::Value =
        serde_json::from_slice(&fs::read(path.join("workspace-state.json")).unwrap()).unwrap();
    assert_eq!(restored, after);
}

/// A chapter archived before its parent was removed can only return under the recovered owner.
#[test]
fn restore_the_parent_story_before_its_removed_chapter() {
    let (_dir, root, id) = chapter();
    let path = Path::new(&root);
    remove(&root, &id).unwrap();
    let child = trash::list(path).unwrap().remove(0);
    delete_story(
        serde_json::from_value(json!({"project_path":root,"story_id":"story-main"})).unwrap(),
    )
    .unwrap();
    let parent = trash::list(path).unwrap().remove(0);
    assert!(trash::restore(path, &child.id).unwrap_err().contains("owning story"));
    assert!(!path.join("stories/story-main").exists());
    trash::restore(path, &parent.id).unwrap();
    trash::restore(path, &child.id).unwrap();
    let body = path.join(format!("stories/story-main/manuscript/{id}.md"));
    assert_eq!(fs::read_to_string(body).unwrap(), "🌊 latest\r\n");
}
