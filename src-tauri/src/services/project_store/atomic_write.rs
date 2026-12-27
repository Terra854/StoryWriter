//! Durable single-file replacements and coordinated document, metadata and revision updates.
use super::path_safety::normalize_project_relative;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use uuid::Uuid;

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
            #[cfg(windows)]
            move_new(&tmp, path)?;
            #[cfg(not(windows))]
            {
                fs::hard_link(&tmp, path)?;
                fs::remove_file(&tmp)?;
            }
        } else {
            #[cfg(windows)]
            replace_checked(path, || fs::rename(&tmp, path))?;
            #[cfg(not(windows))]
            fs::rename(&tmp, path)?;
        }
        #[cfg(unix)]
        File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.map_err(|err| {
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
    after: String,
}

/// Serialize editor writes through one project lock because targets share a revision manifest.
pub struct SaveTransaction<'a> {
    root: &'a Path,
    _lock: File,
    changes: Vec<Change>,
    prepared: bool,
}

impl<'a> SaveTransaction<'a> {
    /// Reconcile interrupted publication before taking another snapshot under the same lock.
    pub fn begin(root: &'a Path) -> Result<Self, String> {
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
        let mut tx = Self { root, _lock: lock, changes: vec![], prepared: false };
        if let Some(record) = read_optional(&tx.journal())? {
            tx.changes = serde_json::from_str(&record).map_err(|_| {
                "Unreadable save journal. Preserve the project and restore from a verified copy."
            })?;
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
            | ["storywriter.project.json"]
            | ["world", "categories.json"] => true,
            ["revisions", "repair", name] => name.ends_with(".jsonl"),
            ["revisions", "patches", name] => {
                name.ends_with(".md")
                    || name.ends_with(".world.json")
                    || name.ends_with(".scene.json")
            }
            ["revisions", "manifest.jsonl" | "imports.json"] => true,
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
        let relative = path.strip_prefix(self.root).map_err(|_| "Invalid save path.")?.to_owned();
        self.target(&relative)?;
        if self.prepared || self.changes.iter().any(|entry| entry.relative == relative) {
            return Err("Duplicate or already prepared save target.".into());
        }
        self.changes.push(Change { relative, before, after });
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
        let bytes = serde_json::to_vec(&self.changes).map_err(|e| e.to_string())?;
        write_new_atomic(&self.journal(), &bytes)?;
        self.prepared = true;
        Ok(())
    }

    /// Roll forward only after confirming that all files still match a recorded side.
    fn publish(&self) -> Result<(), String> {
        for entry in &self.changes {
            let current = read_optional(&self.target(&entry.relative)?)?;
            if current != entry.before && (self.prepared || current.as_ref() != Some(&entry.after))
            {
                // No source has been touched yet. Only a newly created journal with our exact
                // bytes can be cancelled. A reopened journal may already be partly published.
                if self.prepared {
                    let journal = self.journal();
                    let ours = serde_json::to_vec(&self.changes).map_err(|e| e.to_string())?;
                    if !journal.is_symlink() && fs::read(&journal).is_ok_and(|bytes| bytes == ours)
                    {
                        fs::remove_file(&journal).map_err(|e| {
                            format!("{} Could not cancel this pending save: {e}", conflict())
                        })?;
                    }
                }
                return Err(conflict());
            }
        }
        for entry in &self.changes {
            let path = self.target(&entry.relative)?;
            let current = read_optional(&path)?;
            if current.as_ref() == Some(&entry.after) {
                continue;
            }
            // Repeat the check immediately before replace. External writers may ignore our lock.
            if current != entry.before {
                return Err(conflict());
            }
            publish_bytes(&path, entry.after.as_bytes(), entry.before.is_none())?;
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
