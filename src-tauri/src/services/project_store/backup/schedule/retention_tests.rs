//! Disposable projects exercise ownership, recovery and reviewed moves without touching author files.
use super::super::{create_backup, create_reviewed_backup, restore_backup, SEAL};
use super::*;
use crate::services::project_store::project_lifecycle::create_project;

/// Each request uses the production source and UUID, with an isolated device settings directory.
struct Fixture {
    _temp: tempfile::TempDir,
    source: PathBuf,
    project: String,
    parent: PathBuf,
    storage: PathBuf,
}

impl Fixture {
    /// Create a real empty book and a separate backup destination.
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let book = create_project(temp.path(), "Ocean").unwrap();
        let parent = temp.path().join("Copies");
        fs::create_dir(&parent).unwrap();
        Self {
            source: PathBuf::from(book.path),
            project: book.id.to_string(),
            parent,
            storage: temp.path().join("settings"),
            _temp: temp,
        }
    }

    /// Exercise the same cross-window lock and clock logic as the desktop.
    fn run(&self, action: Action, day: i64) -> Result<Status, String> {
        update_at(
            &self.storage,
            Request { source: self.source.clone(), project_id: self.project.clone(), action },
            OffsetDateTime::UNIX_EPOCH + time::Duration::days(day),
        )
    }

    /// Explicit reconfiguration must never inherit ownership from a previous schedule.
    fn enable(&self) -> Schedule {
        self.run(Action::Enable { parent: self.parent.clone() }, 1).unwrap().schedule.unwrap()
    }

    /// Get the active device approval separately from archived ownership receipts.
    fn settings(&self) -> PathBuf {
        fs::read_dir(self.storage.join("backup-schedules"))
            .unwrap()
            .map(|item| item.unwrap().path())
            .find(|p| p.extension().is_some_and(|ext| ext == "json"))
            .unwrap()
    }
}

/// A manual lookalike and a same-UUID clone must survive a reviewed move. The normal
/// restore path should work directly on the retired copy without a special recovery tool.
#[test]
fn only_owned_daily_copies_move_after_a_fresh_review() {
    let f = Fixture::new();
    let first = f.enable();
    let second = f.run(Action::Check, 2).unwrap().schedule.unwrap();
    let last = f.run(Action::Check, 3).unwrap().schedule.unwrap();
    let manual = f.parent.join("StoryWriter 1970-01-01 00-00-00 UTC abcdef12");
    create_backup(&f.source, &manual).unwrap();
    let clone = f._temp.path().join("clone");
    restore_backup(&manual, &clone).unwrap();
    let clone_copy = f.parent.join("Another copy");
    create_backup(&clone, &clone_copy).unwrap();
    let all = f.run(Action::PreviewCleanup { minimum: None }, 3).unwrap().review.unwrap();
    assert_eq!(all.verified, 3);
    assert!(all.candidates.is_empty());
    assert!(f.run(Action::PreviewCleanup { minimum: Some(0) }, 3).is_err());
    let review = f.run(Action::PreviewCleanup { minimum: Some(2) }, 3).unwrap().review.unwrap();
    assert_eq!(review.candidates.len(), 1);
    assert!(review.recoverable > 0);
    let apply = || f.run(Action::ApplyCleanup { minimum: 2, token: review.token.clone() }, 3);
    let guard = operation_lock(&f.storage).unwrap();
    assert!(apply().is_err());
    drop(guard);
    let output = apply().unwrap().retired_folder.unwrap();
    assert!(!f.parent.join(&first.last_folder).exists());
    restore_backup(&Path::new(&output).join(first.last_folder), &f._temp.path().join("restored"))
        .unwrap();
    assert!(apply().is_err());
    for folder in
        [manual, clone_copy, f.parent.join(second.last_folder), f.parent.join(last.last_folder)]
    {
        verify(&folder).unwrap();
    }
}

/// Tampered or missing folders cannot count as survivors. Replacing a reviewed item or
/// switching grants must invalidate the old plan, even with identical project contents.
#[test]
fn changed_selection_and_reconfiguration_require_new_review() {
    let f = Fixture::new();
    let first = f.enable();
    let last = f.run(Action::Check, 2).unwrap().schedule.unwrap();
    let plan = || f.run(Action::PreviewCleanup { minimum: Some(1) }, 2).unwrap().review.unwrap();
    let old = plan();
    let apply = || f.run(Action::ApplyCleanup { minimum: 1, token: old.token.clone() }, 2);
    let initial = f.parent.join(&first.last_folder);
    fs::write(initial.join("foreign.txt"), "personal note").unwrap();
    assert!(apply().is_err());
    assert_eq!(plan().protected, 1);
    assert!(initial.join("foreign.txt").exists());
    let moved = f.parent.join("old home");
    fs::rename(&initial, &moved).unwrap();
    create_backup(&f.source, &initial).unwrap();
    assert!(apply().is_err());
    assert_eq!(plan().protected, 1);
    fs::write(f.parent.join(last.last_folder).join(SEAL), "unverified").unwrap();
    assert!(f.run(Action::Check, 3).unwrap().error.is_some());
    assert!(apply().is_err());
    f.run(Action::Disable, 3).unwrap();
    f.enable();
    assert!(apply().is_err());
    assert_eq!(plan().verified, 1);
    verify(&initial).unwrap();
}

/// Model a successful directory rename followed by interruption before either metadata write.
#[test]
fn receipt_reconciliation_never_creates_a_second_due_copy() {
    let f = Fixture::new();
    let first = f.enable();
    let path = f.settings();
    let prior = fs::read(&path).unwrap();
    let catalog = path.with_extension(format!("{}.receipts", first.schedule_id.unwrap()));
    let old_catalog = fs::read(&catalog).unwrap();
    let second = f.run(Action::Check, 2).unwrap().schedule.unwrap();
    fs::copy(&catalog, path.with_extension("pending")).unwrap();
    fs::write(&path, prior).unwrap();
    fs::write(&catalog, old_catalog).unwrap();
    assert_eq!(f.run(Action::Check, 2).unwrap().schedule.unwrap().last_folder, second.last_folder);
    assert!(f.run(Action::Check, 1).unwrap().error.is_some());
    assert_eq!(fs::read_dir(&f.parent).unwrap().count(), 2);
    assert!(!path.with_extension("pending").exists());
}

/// Never touch a redirected project, the interior of another copy or a source under low-space policy.
#[test]
fn identity_capacity_and_nested_destinations_are_checked_before_copy() {
    let f = Fixture::new();
    let root = f.source.canonicalize().unwrap();
    let backup = f.parent.join("first");
    assert!(create_reviewed_backup(&f.source, &backup, &Uuid::new_v4().to_string(), &root).is_err());
    assert!(create_reviewed_backup(&f.source, &backup, &f.project, &f.parent).is_err());
    assert!(!backup.exists());
    create_reviewed_backup(&f.source, &backup, &f.project, &root).unwrap();
    let peer = f.parent.join("peer");
    create_backup(&f.source, &peer).unwrap();
    for nested in [backup.join("nested"), backup.join("project/stories/nested")] {
        assert!(create_backup(&f.source, &nested).is_err());
        assert!(restore_backup(&peer, &nested).is_err());
        assert!(!nested.exists());
    }
    restore_backup(&backup, &f._temp.path().join("standalone")).unwrap();
    assert!(storage::require_space(10, Some(9)).is_err());
    assert!(storage::require_space(10, None).is_ok());
}

/// A late collaborator edit to the manifest must invalidate the reviewed copy before rename.
#[test]
fn changed_project_during_copy_never_publishes() {
    let f = Fixture::new();
    let root = f.source.canonicalize().unwrap();
    let target = f.parent.join("Review");
    let result = create_bound_backup(&f.source, &target, Some((&f.project, &root)), |_, _| {
        let manifest = root.join("storywriter.project.json");
        let mut data: serde_json::Value = read_json(&manifest)?;
        data["id"] = Uuid::new_v4().to_string().into();
        write_json(&manifest, &data)
    });
    assert!(result.is_err());
    assert!(!target.exists());
}

/// A failed second rename leaves every copy recoverable. A new review must not claim
/// that it can move a previously retired copy again.
#[test]
fn partial_retirement_preserves_both_locations_and_the_newest_copy() {
    let f = Fixture::new();
    let first = f.enable();
    let second = f.run(Action::Check, 2).unwrap().schedule.unwrap();
    let latest = f.run(Action::Check, 3).unwrap().schedule.unwrap();
    let path = f.settings();
    let root = f.source.canonicalize().unwrap();
    let mut catalog = confirmed(&path, &latest, &root, &f.project).unwrap().unwrap();
    let plan = retention::review(&catalog, Some(1)).unwrap();
    let mut moved = None;
    let result = retention::apply_with_move(&path, &mut catalog, 1, &plan.token, |from, to| {
        if moved.is_some() {
            return Err("Unavailable drive".into());
        }
        super::super::publish_exclusive(from, to)?;
        moved = Some(to.to_owned());
        Ok(())
    });
    let moved = moved.unwrap();
    assert!(result.unwrap_err().contains(&moved.parent().unwrap().display().to_string()));
    assert!(!f.parent.join(first.last_folder).exists());
    for folder in [moved, f.parent.join(second.last_folder), f.parent.join(latest.last_folder)] {
        verify(&folder).unwrap();
    }
    let fresh = f.run(Action::PreviewCleanup { minimum: Some(1) }, 3).unwrap().review.unwrap();
    assert_eq!((fresh.verified, fresh.candidates.len()), (2, 1));
}
