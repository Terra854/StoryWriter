//! Offline backup, rescue and restore checks using an isolated project and separate locations.
use super::*;
use crate::services::project_store::project_lifecycle::{
    create_project, open_project, read_document, read_workspace, save_document,
};

/// Include real revisions, exact terminators and an author decision alongside explicitly private files.
fn fixture(parent: &Path) -> PathBuf {
    let project = create_project(parent, "Island").unwrap();
    let root = PathBuf::from(project.path);
    save_document(&root, "story-main", "chapter-1", "First version\r\n").unwrap();
    save_document(&root, "story-main", "chapter-1", "Blank line follows 😀  \r\n\r\n").unwrap();
    for (name, content) in [
        ("world/entries/isle.md", "An island\n"),
        ("world/entries/isle.facts.jsonl", r#"{"id":"one","status":"accepted"}"#),
        ("world/retired-entry-ids.json", r#"["old-entry"]"#),
        ("revisions/repair/invalid.jsonl", "broken row"),
        ("revisions/patches/before.world.json", "{}"),
        ("ai/continuity-issue-states.json", r#"[{"status":"ignored"}]"#),
        ("ai/writing-guides.json", r#"{"guides":[{"name":"Narration"}]}"#),
        ("timeline/events.jsonl", r#"{"id":"storm"}"#),
        ("settings.json", "private-settings-and-secret"),
        ("workspace-state.json", "private-session"),
        ("cache/story-memory.sqlite", "private-cache"),
        ("ai/traces/conversation.jsonl", "private-trace"),
        ("ai/captures/model.json", "private-capture"),
        ("harness/runs/inference.json", "private-harness"),
        ("exports/private.md", "private-export"),
        ("credentials.json", "private-credential"),
    ] {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    let entry = serde_json::json!({
        "id":"isle","project_id":project.id.to_string(),"category_id":"places",
        "name":"Island","aliases":["Blank"],"status":"draft","summary":"An island",
        "notes_path":"world/entries/isle.md","pinned":false
    });
    fs::write(root.join("world/entries/isle.json"), serde_json::to_vec(&entry).unwrap()).unwrap();
    let metadata = root.join("stories/story-main/manuscript/chapter-1.json");
    let mut item: serde_json::Value =
        serde_json::from_slice(&fs::read(&metadata).unwrap()).unwrap();
    item["entity_links"] = serde_json::json!([{"id":"one","document_id":"chapter-1","entry_id":"isle","range_start":0,"range_end":5,"text":"Blank"}]);
    fs::write(metadata, serde_json::to_vec(&item).unwrap()).unwrap();
    root
}

/// A restored folder stands alone without any of the original files or private editor state.
#[test]
fn saved_sources_links_history_and_decisions_reopen_offline() {
    let parent = tempfile::tempdir().unwrap();
    let root = fixture(parent.path());
    let destination = parent.path().join("backup");
    let copy = parent.path().join("restored");
    let expected = inventory(&root, false).unwrap();
    let summary = create_backup(&root, &destination).unwrap();
    assert_eq!(summary.files, expected.len());
    for name in [
        "world/entries/isle.md",
        "world/entries/isle.facts.jsonl",
        "world/retired-entry-ids.json",
        "revisions/manifest.jsonl",
        "revisions/repair/invalid.jsonl",
        "revisions/patches/before.world.json",
        "ai/continuity-issue-states.json",
        "ai/writing-guides.json",
        "calendar.json",
        "timeline/events.jsonl",
        "stories/story-main/outline.json",
    ] {
        assert!(expected.contains_key(name), "{name}");
    }
    for name in [
        "settings.json",
        "workspace-state.json",
        "cache/story-memory.sqlite",
        "ai/traces/conversation.jsonl",
        "ai/captures/model.json",
        "harness/runs/inference.json",
        "exports/private.md",
        "credentials.json",
    ] {
        assert!(!destination.join("project").join(name).exists(), "{name}");
    }
    fs::rename(&root, parent.path().join("unavailable")).unwrap();
    let restored = restore_backup(&destination, &copy).unwrap();
    assert_eq!(restored.project_id, summary.project_id);
    assert_eq!(inventory(&copy, true).unwrap(), expected);
    assert_eq!(open_project(&copy).unwrap().id.to_string(), summary.project_id);
    let chapter = read_document(&copy, "story-main", "chapter-1").unwrap();
    assert_eq!(chapter.content, "Blank line follows 😀  \r\n\r\n");
    assert_eq!(chapter.entity_links[0].text, "Blank");
    assert_eq!(chapter.entity_links[0].status, "verified");
    assert_eq!(read_workspace(&copy).unwrap().world_entries[0].id, "isle");
}

/// Refuse nested and occupied paths, including empty directories. No failed copy prunes a good one.
#[test]
fn collisions_corruption_and_path_tampering_never_publish() {
    let parent = tempfile::tempdir().unwrap();
    let root = fixture(parent.path());
    let backup = parent.path().join("good");
    let dest = parent.path().join("copy");
    assert!(create_backup(&root, &root.join("nested")).is_err());
    create_backup(&root, &backup).unwrap();
    let manifest = backup.join(INDEX);
    let bytes = fs::read(&manifest).unwrap();
    assert!(create_backup(&root, &backup).is_err());
    assert_eq!(fs::read(&manifest).unwrap(), bytes);
    assert!(restore_backup(&backup, &backup.join("nested")).is_err());
    assert!(restore_backup(&backup, &root).is_err());
    fs::create_dir(&dest).unwrap();
    assert!(restore_backup(&backup, &dest).is_err());
    assert!(dest.is_dir());
    let fresh = parent.path().join("fresh");
    let path = backup.join("project/world/entries/isle.md");
    let original = fs::read(&path).unwrap();
    fs::write(&path, "An islet!\n").unwrap();
    assert!(restore_backup(&backup, &fresh).is_err());
    assert!(!fresh.exists());
    fs::write(&path, original).unwrap();
    let mut altered: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    altered["files"]["../escape"] = altered["files"]["calendar.json"].clone();
    let altered_bytes = serde_json::to_vec(&altered).unwrap();
    fs::write(&manifest, &altered_bytes).unwrap();
    // Even a recomputed seal cannot authorize an index path from outside the payload.
    fs::write(backup.join(SEAL), format!("{:x}", Sha256::digest(&altered_bytes))).unwrap();
    assert!(restore_backup(&backup, &fresh).is_err());
    assert!(!fresh.exists());
    assert!(!parent.path().join("escape").exists());
    fs::write(backup.join(SEAL), format!("{:x}", Sha256::digest(&bytes))).unwrap();
    fs::write(&manifest, bytes).unwrap();
    fs::write(backup.join("project/extra.txt"), "untracked").unwrap();
    assert!(restore_backup(&backup, &fresh).is_err());
    assert!(!fresh.exists());
}

/// A divergent journal belongs in a separate inspection folder, never in the new project's replay path.
#[test]
fn rescue_never_replays_or_mutates_a_broken_journal() {
    let parent = tempfile::tempdir().unwrap();
    let root = fixture(parent.path());
    let dest = parent.path().join("rescue");
    let pending = root.join("revisions/.pending-editor-save");
    fs::write(&pending, "damaged journal").unwrap();
    assert!(create_backup(&root, &parent.path().join("invalid")).is_err());
    rescue_copy(&root, &dest).unwrap();
    assert_eq!(fs::read_to_string(&pending).unwrap(), "damaged journal");
    assert!(!dest.join("revisions/.pending-editor-save").exists());
    assert_eq!(
        fs::read_to_string(dest.join(".rescue/.pending-editor-save")).unwrap(),
        "damaged journal"
    );
    assert_eq!(inventory(&root, false).unwrap(), inventory(&dest, false).unwrap());
    assert!(rescue_copy(&root, &dest).is_err());
}

/// Deleted chapters remain recoverable, while orphaned unindexed payloads stay out of the copy.
#[test]
fn deleted_work_keeps_its_verified_owner_and_payloads() {
    use crate::models::document_store_delete_documents::DeleteDocumentRequest;
    use crate::services::document_store::{delete_documents::delete_document, trash};
    let parent = tempfile::tempdir().unwrap();
    let root = PathBuf::from(create_project(parent.path(), "Old chapter").unwrap().path);
    save_document(&root, "story-main", "chapter-1", "Before deletion\n").unwrap();
    delete_document(DeleteDocumentRequest {
        project_path: root.to_string_lossy().into_owned(),
        story_id: "story-main".into(),
        document_id: "chapter-1".into(),
    })
    .unwrap();
    let orphan = format!("trash/{}/0.bin", Uuid::new_v4());
    fs::create_dir_all(root.join(&orphan).parent().unwrap()).unwrap();
    fs::write(root.join(&orphan), "untracked").unwrap();
    let backup = parent.path().join("backup");
    let restored = parent.path().join("new");
    create_backup(&root, &backup).unwrap();
    assert!(!backup.join("project").join(orphan).exists());
    restore_backup(&backup, &restored).unwrap();
    let item = trash::list(&restored).unwrap().pop().unwrap();
    trash::restore(&restored, &item.id).unwrap();
    assert_eq!(
        read_document(&restored, "story-main", "chapter-1").unwrap().content,
        "Before deletion\n"
    );
    assert!(!root.join("stories/story-main/manuscript/chapter-1.md").exists());
}

/// A late collision or interrupted write leaves the winning destination and good backups alone.
#[test]
fn publication_never_replaces_a_racing_empty_folder() {
    let parent = tempfile::tempdir().unwrap();
    let dest = parent.path().join("claimed");
    let result = publish(&dest, |stage| {
        fs::write(stage.join("partial"), "unverified").unwrap();
        fs::create_dir(&dest).unwrap();
        Ok(())
    });
    assert!(result.is_err());
    assert!(dest.is_dir());
    assert!(!dest.join("partial").exists());
    assert_eq!(fs::read_dir(parent.path()).unwrap().count(), 1);
}

/// Even a link deep inside an otherwise permitted source tree cannot introduce outside files.
#[test]
fn nested_redirects_are_rejected_on_source_and_restore() {
    let parent = tempfile::tempdir().unwrap();
    let root = fixture(parent.path());
    let backup = parent.path().join("external");
    create_backup(&root, &backup).unwrap();
    let outside = parent.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("private.md"), "private").unwrap();
    for tree in [&root, &backup.join("project")] {
        let link = tree.join("stories/story-main/manuscript/alias");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        #[cfg(windows)]
        {
            // Creating a junction exercises actual redirection on non-admin Windows
            // test hosts, where creating a symbolic link requires extra privileges.
            use std::os::windows::process::CommandExt;
            let result=std::process::Command::new("powershell.exe")
                .creation_flags(0x08000000)
                .args(["-NoProfile","-NonInteractive","-Command",
                    "New-Item -ItemType Junction -Path $env:TEST_LINK -Target $env:TEST_TARGET -ErrorAction Stop | Out-Null"])
                .env("TEST_LINK",&link).env("TEST_TARGET",&outside)
                .status().unwrap();
            assert!(result.success());
        }
    }
    assert_eq!(create_backup(&root, &parent.path().join("other")).unwrap_err(), REDIRECT);
    assert_eq!(restore_backup(&backup, &parent.path().join("restored")).unwrap_err(), REDIRECT);
}
