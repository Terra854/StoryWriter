//! Durable single-file replacements and coordinated document, metadata and revision updates.
use super::path_safety::normalize_project_relative;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use uuid::Uuid;

mod reconciliation;
#[cfg(test)]
mod tests;
pub use reconciliation::{read_consistent, read_consistent_bound, verify_project};

/// A unique sibling keeps concurrent writes from sharing or truncating one temporary file.
pub fn write_atomic(path: impl AsRef<Path>, content: &[u8]) -> Result<(), String> {
    publish_bytes(path.as_ref(), content, false)
}

/// Restore and initial publication must never replace an unrelated target.
pub(crate) fn write_new_atomic(path: &Path, content: &[u8]) -> Result<(), String> {
    publish_bytes(path, content, true)
}

/// New source files must appear complete without ever replacing a racing writer's file.
/// A sibling move on Windows avoids a transient delete-pending link during the next save.
fn publish_bytes(path: &Path, content: &[u8], exclusive: bool) -> Result<(), String> {
    publish_guarded(path, content, exclusive, || Ok(()))
}

/// Recheck after flushing the temporary file, including before each delayed Windows retry.
fn publish_guarded(
    path: &Path,
    content: &[u8],
    exclusive: bool,
    mut validate: impl FnMut() -> Result<(), String>,
) -> Result<(), String> {
    let parent = path.parent().ok_or("Missing output directory")?;
    fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    let tmp = parent.join(format!(".storywriter-{}.tmp", Uuid::new_v4().simple()));
    let mut file =
        OpenOptions::new().write(true).create_new(true).open(&tmp).map_err(|e| e.to_string())?;
    let result = (|| -> std::io::Result<()> {
        file.write_all(content)?;
        file.sync_all()?;
        drop(file);
        if exclusive {
            validate().map_err(std::io::Error::other)?;
            #[cfg(windows)]
            move_new(&tmp, path)?;
            #[cfg(not(windows))]
            {
                fs::hard_link(&tmp, path)?;
                fs::remove_file(&tmp)?;
            }
        } else {
            #[cfg(windows)]
            replace_checked(path, || {
                validate().map_err(std::io::Error::other)?;
                fs::rename(&tmp, path)
            })?;
            #[cfg(not(windows))]
            {
                validate().map_err(std::io::Error::other)?;
                fs::rename(&tmp, path)?;
            }
        }
        #[cfg(unix)]
        File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.map_err(|err| {
        if err.to_string().starts_with("save_conflict:") {
            return err.to_string();
        }
        format!(
            "Could not {} {}. {err}",
            if exclusive { "create" } else { "replace" },
            path.file_name().unwrap_or_default().to_string_lossy()
        )
    })
}

/// Windows can briefly deny replacement of a newly published file. A delayed retry must not
/// replace an external edit that arrived while the destination was busy.
#[cfg(windows)]
fn replace_checked(
    path: &Path,
    mut publish: impl FnMut() -> std::io::Result<()>,
) -> std::io::Result<()> {
    fn baseline(path: &Path) -> std::io::Result<Option<Vec<u8>>> {
        match fs::read(path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }
    let original = baseline(path)?;
    for delay in [5, 15, 45, 100] {
        match publish() {
            Err(e) if matches!(e.raw_os_error(), Some(5 | 32 | 33)) => {
                std::thread::sleep(std::time::Duration::from_millis(delay));
                if path.is_symlink() || baseline(path)? != original {
                    return Err(std::io::Error::other(conflict()));
                }
            }
            result => return result,
        }
    }
    publish()
}

/// Reproduce a denied replace both with and without an intervening independent writer.
#[test]
#[cfg(windows)]
fn delayed_replacement_rechecks_the_destination() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("entry.json");
    fs::write(&path, "before").unwrap();
    for changed in [false, true] {
        let mut attempts = 0;
        let result = replace_checked(&path, || {
            attempts += 1;
            if attempts == 1 {
                if changed {
                    fs::write(&path, "outside").unwrap();
                }
                return Err(std::io::Error::from_raw_os_error(5));
            }
            Ok(())
        });
        if changed {
            assert!(result.unwrap_err().to_string().contains("save_conflict"));
            assert_eq!(attempts, 1);
            assert_eq!(fs::read_to_string(&path).unwrap(), "outside");
        } else {
            result.unwrap();
            assert_eq!(attempts, 2);
        }
    }
}

/// Move a synced staging file or directory without replacing a racing destination.
#[cfg(windows)]
pub(crate) fn move_new(stage: &Path, target: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileW(source: *const u16, destination: *const u16) -> i32;
    }
    let from: Vec<_> = stage.as_os_str().encode_wide().chain([0]).collect();
    let to: Vec<_> = target.as_os_str().encode_wide().chain([0]).collect();
    if from[..from.len() - 1].contains(&0) || to[..to.len() - 1].contains(&0) {
        return Err(std::io::Error::from(ErrorKind::InvalidInput));
    }
    // SAFETY: Both buffers contain a single terminating NUL and live through the call.
    if unsafe { MoveFileW(from.as_ptr(), to.as_ptr()) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Fingerprint exact bytes including missing optional files and component boundaries.
pub fn disk_version(parts: &[Option<&str>]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        if let Some(text) = part {
            hash.update([1]);
            hash.update((text.len() as u64).to_be_bytes());
            hash.update(text.as_bytes());
        } else {
            hash.update([0]);
        }
    }
    format!("{:x}", hash.finalize())
}

/// Missing optional facts or a new revision file are distinct from failed reads.
pub fn read_optional(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("Could not read existing save data: {err}")),
    }
}

/// Use a stable reason code so the UI can offer conflict recovery without losing the draft.
pub fn check_version(expected: Option<&str>, actual: &str) -> Result<(), String> {
    if expected.is_some_and(|version| version != actual) {
        return Err(conflict());
    }
    Ok(())
}

/// Keep conflict messages free of paths, private content and the proposed replacement.
fn conflict() -> String {
    "save_conflict: Files changed on disk. Keep this draft and compare the external version before saving again.".into()
}

/// Store both sides until the complete set, including the revision record, is durable.
#[derive(Serialize, Deserialize)]
struct Change {
    relative: PathBuf,
    before: Option<String>,
    /// Only a bound restore of a previously absent world facts file can remove a file.
    after: Option<String>,
    /// New journals bind the whole ordered set on its first row. Legacy arrays omit this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    binding: Option<String>,
}

/// Serialize editor writes through one project lock because targets share a revision manifest.
pub struct SaveTransaction<'a> {
    root: &'a Path,
    resolved: PathBuf,
    project_id: String,
    _lock: File,
    changes: Vec<Change>,
    prepared: bool,
}

impl<'a> SaveTransaction<'a> {
    /// Reconcile interrupted publication before taking another snapshot under the same lock.
    pub fn begin(root: &'a Path) -> Result<Self, String> {
        let project_id = super::manifest_repository::read_manifest(root)?.id;
        let resolved = fs::canonicalize(root).map_err(|e| e.to_string())?;
        Self::begin_bound(root, &project_id, &resolved)
    }

    /// Validate the opened identity before touching a redirected folder or replaying an old save.
    pub fn begin_bound(
        root: &'a Path,
        expected_id: &str,
        expected_root: &Path,
    ) -> Result<Self, String> {
        Self::open_locked(root, expected_id, expected_root, true)
    }

    /// A reviewed action must never replay unrelated writes before checking its snapshot.
    pub fn begin_review(
        root: &'a Path,
        expected_id: &str,
        expected_root: &Path,
    ) -> Result<Self, String> {
        Self::open_locked(root, expected_id, expected_root, false)
    }

    /// Check the opened owner on both sides of the lock, including blocked writers.
    fn open_locked(
        root: &'a Path,
        expected_id: &str,
        expected_root: &Path,
        recover: bool,
    ) -> Result<Self, String> {
        verify_project(root, expected_id, expected_root)?;
        let history = root.join("revisions");
        fs::create_dir_all(&history).map_err(|e| e.to_string())?;
        if fs::canonicalize(&history).map_err(|e| e.to_string())?
            != fs::canonicalize(root).map_err(|e| e.to_string())?.join("revisions")
            || history.join(".editor-save.lock").is_symlink()
            || history.join(".pending-editor-save").is_symlink()
        {
            return Err("Invalid revision directory.".into());
        }
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(history.join(".editor-save.lock"))
            .map_err(|e| e.to_string())?;
        lock.lock().map_err(|e| e.to_string())?;
        verify_project(root, expected_id, expected_root)?;
        let mut tx = Self {
            root,
            resolved: expected_root.to_owned(),
            project_id: expected_id.to_owned(),
            _lock: lock,
            changes: vec![],
            prepared: false,
        };
        if !recover {
            if tx.journal().try_exists().map_err(|e| e.to_string())?
                || root.join("trash/pending.json").try_exists().map_err(|e| e.to_string())?
            {
                return Err("save_conflict: Reopen the project to recover pending changes, then review again.".into());
            }
            return Ok(tx);
        }
        if let Some(record) = read_optional(&tx.journal())? {
            tx.changes = serde_json::from_str(&record).map_err(|_| {
                "Unreadable save journal. Preserve the project and restore from a verified copy."
            })?;
            tx.validate_journal()?;
            tx.publish()?;
            tx.changes.clear();
        }
        crate::services::document_store::trash::recover_pending_locked(root)?;
        Ok(tx)
    }

    /// Journal filenames are application-owned and never taken from the editor request.
    fn journal(&self) -> PathBuf {
        self.root.join("revisions/.pending-editor-save")
    }

    /// Only editor-owned project files are eligible for journal recovery. Reject link escapes.
    fn target(&self, relative: &Path) -> Result<PathBuf, String> {
        let relative = normalize_project_relative(relative)?;
        let parts: Vec<_> = relative.iter().map(|part| part.to_str().unwrap_or("")).collect();
        let valid = match parts.as_slice() {
            ["world", "entries", name] => {
                name.ends_with(".md") || name.ends_with(".json") || name.ends_with(".facts.jsonl")
            }
            ["stories", _, "manuscript", name] => name.ends_with(".md") || name.ends_with(".json"),
            ["stories", _, "story.json" | "outline.json" | "publication.json"]
            | ["ai", "writing-guides.json"]
            | ["storywriter.project.json" | "planning.json" | "calendar.json"]
            | ["timeline", "events.jsonl"]
            | ["world", "categories.json"] => true,
            ["revisions", "repair", name] => name.ends_with(".jsonl"),
            ["revisions", "patches", name] => {
                name.ends_with(".md")
                    || name.ends_with(".world.json")
                    || name.ends_with(".scene.json")
            }
            ["revisions", "manifest.jsonl" | "imports.json" | "editorial.json"] => true,
            _ => false,
        };
        if !valid {
            return Err("Invalid save journal target.".into());
        }
        let path = self.root.join(&relative);
        let canonical = fs::canonicalize(self.root).map_err(|e| e.to_string())?;
        let parent = fs::canonicalize(path.parent().ok_or("Invalid save target.")?)
            .map_err(|e| e.to_string())?;
        if parent != canonical.join(relative.parent().ok_or("Invalid save target.")?)
            || path.is_symlink()
        {
            return Err("Save path must stay within the project.".into());
        }
        Ok(path)
    }

    /// A caller supplies exactly what it read, so even changes during rendering are caught.
    pub fn stage(
        &mut self,
        path: &Path,
        before: Option<String>,
        after: String,
    ) -> Result<(), String> {
        self.stage_change(path, before, Some(after))
    }

    /// Restore an explicitly absent facts companion. Empty files have different version hashes.
    pub fn remove_facts(&mut self, path: &Path, before: String) -> Result<(), String> {
        if !self.facts_target(path) {
            return Err(conflict());
        }
        self.stage_change(path, Some(before), None)
    }

    /// Keep the absence of a companion in the reviewed set across interrupted writes.
    /// This row is always a no-op or a conflict, never permission to delete a new file.
    pub fn expect_absent_facts(&mut self, path: &Path) -> Result<(), String> {
        if !self.facts_target(path) {
            return Err(conflict());
        }
        self.stage_change(path, None, None)
    }

    /// Exclude every mandatory project file from both new removals and journal replay.
    fn facts_target(&self, path: &Path) -> bool {
        path.parent().is_some_and(|parent| parent == self.root.join("world/entries"))
            && path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_suffix(".facts.jsonl"))
                .is_some_and(|id| !id.is_empty())
    }

    /// A transaction may target a file at most once, including optional removals.
    fn stage_change(
        &mut self,
        path: &Path,
        before: Option<String>,
        after: Option<String>,
    ) -> Result<(), String> {
        let relative = path.strip_prefix(self.root).map_err(|_| "Invalid save path.")?.to_owned();
        self.target(&relative)?;
        if self.prepared || self.changes.iter().any(|entry| entry.relative == relative) {
            return Err("Duplicate or already prepared save target.".into());
        }
        self.changes.push(Change { relative, before, after, binding: None });
        Ok(())
    }

    /// Publish the journal first. A crash after this point can finish from the exact stored bytes.
    pub fn prepare(&mut self) -> Result<(), String> {
        if self.prepared || self.changes.is_empty() {
            return Err("Invalid save transaction.".into());
        }
        for entry in &self.changes {
            if read_optional(&self.target(&entry.relative)?)? != entry.before {
                return Err(conflict());
            }
        }
        self.changes[0].binding = Some(self.fingerprint()?);
        self.validate_journal()?;
        let bytes = serde_json::to_vec(&self.changes).map_err(|e| e.to_string())?;
        publish_guarded(&self.journal(), &bytes, true, || self.check_owner())?;
        self.prepared = true;
        Ok(())
    }

    /// Cancel only our untouched journal. Once a destination has changed, the complete
    /// record must survive for recovery even if another process edits a later target.
    fn reject_conflict(&self, published: bool) -> Result<(), String> {
        if self.prepared && !published {
            self.check_owner()?;
            self.check_journal()?;
            fs::remove_file(self.journal())
                .map_err(|e| format!("{} Could not cancel this pending save: {e}", conflict()))?;
        }
        Err(conflict())
    }

    /// Roll forward only after confirming that all files still match a recorded side.
    fn publish(&self) -> Result<(), String> {
        self.check_owner()?;
        self.check_journal()?;
        for entry in &self.changes {
            let current = read_optional(&self.target(&entry.relative)?)?;
            if current != entry.before && (self.prepared || current != entry.after) {
                return self.reject_conflict(false);
            }
        }
        let mut published = false;
        for entry in &self.changes {
            let path = self.target(&entry.relative)?;
            let current = read_optional(&path)?;
            if current == entry.after && (!self.prepared || current == entry.before) {
                continue;
            }
            // Repeat the check immediately before replace. External writers may ignore our lock.
            if current != entry.before {
                return self.reject_conflict(published);
            }
            let verify = || {
                self.check_owner()?;
                if read_optional(&self.target(&entry.relative)?)? != entry.before {
                    return self.reject_conflict(published);
                }
                Ok(())
            };
            if let Some(bytes) = &entry.after {
                publish_guarded(&path, bytes.as_bytes(), entry.before.is_none(), verify)?;
            } else {
                self.check_journal()?;
                verify()?;
                fs::remove_file(&path)
                    .map_err(|e| format!("Could not restore absent facts: {e}"))?;
            }
            published = true;
        }
        self.check_owner()?;
        for entry in &self.changes {
            if read_optional(&self.target(&entry.relative)?)? != entry.after {
                return Err(conflict());
            }
        }
        self.check_journal()?;
        if !self.prepared {
            self.record_replay()?;
        }
        fs::remove_file(self.journal())
            .map_err(|e| format!("Could not retire the published save journal. {e}"))
    }

    /// A successful acknowledgement means every file and the revision are committed.
    pub fn commit(mut self) -> Result<(), String> {
        if !self.prepared {
            self.prepare()?;
        }
        self.publish()
    }
}

/// Opening a project without a pending journal never requires a writable lock file.
pub fn recover_editor_save(root: &Path) -> Result<bool, String> {
    if root.join("revisions/.pending-editor-save").try_exists().map_err(|e| e.to_string())?
        || root.join("trash/pending.json").try_exists().map_err(|e| e.to_string())?
    {
        drop(SaveTransaction::begin(root)?);
        return Ok(true);
    }
    Ok(false)
}
