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
    let path = path.as_ref();
    let parent = path.parent().ok_or("Missing output directory")?;
    fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    let tmp = parent.join(format!(".storywriter-{}.tmp", Uuid::new_v4().simple()));
    let mut file =
        OpenOptions::new().write(true).create_new(true).open(&tmp).map_err(|e| e.to_string())?;
    let result = (|| -> std::io::Result<()> {
        file.write_all(content)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)?;
        #[cfg(unix)]
        File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.map_err(|err| err.to_string())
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
        if !fs::canonicalize(&history)
            .map_err(|e| e.to_string())?
            .starts_with(fs::canonicalize(root).map_err(|e| e.to_string())?)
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
            ["revisions", "patches", name] => {
                name.ends_with(".md") || name.ends_with(".world.json")
            }
            ["revisions", "manifest.jsonl"] => true,
            _ => false,
        };
        if !valid {
            return Err("Invalid save journal target.".into());
        }
        let path = self.root.join(relative);
        let canonical = fs::canonicalize(self.root).map_err(|e| e.to_string())?;
        let parent = fs::canonicalize(path.parent().ok_or("Invalid save target.")?)
            .map_err(|e| e.to_string())?;
        if !parent.starts_with(canonical) || path.is_symlink() {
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
        write_atomic(self.journal(), &bytes)?;
        self.prepared = true;
        Ok(())
    }

    /// Roll forward only after confirming that all files still match a recorded side.
    fn publish(&self) -> Result<(), String> {
        for entry in &self.changes {
            let current = read_optional(&self.target(&entry.relative)?)?;
            if current != entry.before && current.as_ref() != Some(&entry.after) {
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
            write_atomic(&path, entry.after.as_bytes())?;
        }
        fs::remove_file(self.journal()).map_err(|e| e.to_string())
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
pub fn recover_editor_save(root: &Path) -> Result<(), String> {
    if root.join("revisions/.pending-editor-save").try_exists().map_err(|e| e.to_string())? {
        drop(SaveTransaction::begin(root)?);
    }
    Ok(())
}
