//! First-launch safety on real temporary directories, without an app profile or model.
use super::*;
use std::sync::Barrier;

/// Simultaneous requests must never mix one creator's manifest with another's story.
#[test]
fn same_name_creators_publish_exactly_one_complete_project() {
    let parent = tempfile::tempdir().unwrap();
    let start = Barrier::new(2);
    let attempt = || {
        start.wait();
        create_project(parent.path(), "First novel")
    };
    let results = std::thread::scope(|scope| {
        let second = scope.spawn(attempt);
        [attempt(), second.join().unwrap()]
    });
    let mut winners = results.into_iter().flatten();
    let winner = winners.next().unwrap();
    assert!(winners.next().is_none());
    assert_eq!(fs::read_dir(parent.path()).unwrap().count(), 1);
    assert_eq!(open_project(&winner.path).unwrap().id, winner.id);
    let workspace = read_workspace(&winner.path).unwrap();
    assert_eq!(workspace.project_id, winner.id.to_string());
    assert_eq!(workspace.stories.len(), 1);
    assert_eq!(workspace.stories[0].project_id, workspace.project_id);
    assert_eq!(workspace.documents.len(), 1);
    let active = read_active_document(&winner.path).unwrap().unwrap();
    assert_eq!(active.title, "Chapter 1");
    assert!(active.content.is_empty());
}

/// A failed first manuscript write must leave neither a visible destination nor a staging tree.
#[test]
fn failed_initialization_never_publishes_or_occupies_the_name() {
    let parent = tempfile::tempdir().unwrap();
    let destination = parent.path().canonicalize().unwrap().join("Retry");
    let failed = publish(&destination, |stage| {
        ensure_project_layout(stage)?;
        write_default_files(stage)?;
        fs::write(stage.join("stories/story-main"), "obstruction").unwrap();
        write_initial_story(stage, "owner", "Retry", "story-main", "chapter-1")
    });
    assert!(failed.is_err());
    assert_eq!(fs::read_dir(parent.path()).unwrap().count(), 0);
    create_project(parent.path(), "Retry").unwrap();
}

/// Legacy unbound journals can be eligible for replay under a nonempty but malformed ID.
/// Correcting the manifest later should recover the exact same journal and missing layout.
#[test]
fn invalid_owner_or_format_cannot_repair_replay_or_purge() {
    let parent = tempfile::tempdir().unwrap();
    let root = PathBuf::from(create_project(parent.path(), "Recover").unwrap().path);
    let original = read_manifest(&root).unwrap();
    let journal = root.join("revisions/.pending-editor-save");
    let pending = r#"[{"relative":"stories/story-main/manuscript/chapter-1.md","before":"","after":"approved"}]"#;
    let legacy = root.join("ai/traces/response-recovery.jsonl");
    fs::write(&journal, pending).unwrap();
    fs::write(&legacy, "fixture").unwrap();
    fs::remove_dir(root.join("exports")).unwrap();
    for broken in [
        ProjectManifest { id: "invalid".into(), ..original.clone() },
        ProjectManifest { format_version: "2.0.0".into(), ..original.clone() },
    ] {
        write_manifest(&root, &broken).unwrap();
        assert!(open_project(&root).is_err());
        assert_eq!(fs::read_to_string(&journal).unwrap(), pending);
        assert_eq!(fs::read_to_string(&legacy).unwrap(), "fixture");
        assert_eq!(fs::read(root.join("stories/story-main/manuscript/chapter-1.md")).unwrap(), b"");
        assert!(!root.join("revisions/.editor-save.lock").exists());
        assert!(!root.join("exports").exists());
    }
    write_manifest(&root, &original).unwrap();
    let opened = open_project(&root).unwrap();
    assert_eq!(opened.id.to_string(), original.id);
    assert_eq!(read_active_document(&root).unwrap().unwrap().content, "approved");
    assert!(root.join("exports").is_dir());
    assert!(!journal.exists());
    assert!(!legacy.exists());
}

/// Layout validation must finish before even unrelated early repairs or journal replay.
#[test]
fn obstructed_layout_leaves_missing_folders_and_pending_save_untouched() {
    let parent = tempfile::tempdir().unwrap();
    let root = PathBuf::from(create_project(parent.path(), "Obstructed").unwrap().path);
    let path = root.join("stories/story-main/manuscript/chapter-1.md");
    let mut save = SaveTransaction::begin(&root).unwrap();
    save.stage(&path, Some(String::new()), "pending".into()).unwrap();
    save.prepare().unwrap();
    drop(save);
    fs::remove_dir(root.join("world/entries")).unwrap();
    fs::remove_dir(root.join("cache")).unwrap();
    fs::write(root.join("cache"), "preserve").unwrap();
    assert!(open_project(&root).is_err());
    assert!(!root.join("world/entries").exists());
    assert_eq!(fs::read_to_string(root.join("cache")).unwrap(), "preserve");
    assert!(root.join("revisions/.pending-editor-save").is_file());
    assert_eq!(fs::read(path).unwrap(), b"");
}

/// Exercise an actual Windows junction without requiring elevated symlink privileges.
#[cfg(any(unix, windows))]
fn link_directory(link: &Path, target: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let status = std::process::Command::new("powershell.exe")
            .creation_flags(0x08000000)
            .args(["-NoProfile", "-NonInteractive", "-Command",
                "New-Item -ItemType Junction -Path $env:TEST_LINK -Target $env:TEST_TARGET -ErrorAction Stop | Out-Null"])
            .env("TEST_LINK", link)
            .env("TEST_TARGET", target)
            .status()
            .unwrap();
        assert!(status.success());
    }
}

/// A redirected parent must not acquire missing child directories in an unrelated folder.
#[test]
#[cfg(any(unix, windows))]
fn redirected_layout_and_root_are_rejected_before_repairs() {
    let parent = tempfile::tempdir().unwrap();
    let root = PathBuf::from(create_project(parent.path(), "Redirect").unwrap().path);
    fs::remove_dir(root.join("exports")).unwrap();
    let alias = parent.path().join("alias");
    link_directory(&alias, &root);
    assert!(open_project(&alias).is_err());
    assert!(open_project(alias.join("")).is_err());
    assert!(!root.join("exports").exists());
    let outside = parent.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::rename(root.join("world"), root.join("original-world")).unwrap();
    link_directory(&root.join("world"), &outside);
    assert!(open_project(&root).is_err());
    assert!(!root.join("exports").exists());
    assert_eq!(fs::read_dir(outside).unwrap().count(), 0);
}

/// A project-looking folder must not acquire the identity of a linked manifest.
#[test]
#[cfg(unix)]
fn linked_manifest_is_rejected_before_repair() {
    let parent = tempfile::tempdir().unwrap();
    let source = create_project(parent.path(), "Source").unwrap();
    let other = parent.path().join("Other");
    fs::create_dir(&other).unwrap();
    std::os::unix::fs::symlink(manifest_path(source.path), manifest_path(&other)).unwrap();
    assert!(open_project(&other).is_err());
    assert_eq!(fs::read_dir(other).unwrap().count(), 1);
}
