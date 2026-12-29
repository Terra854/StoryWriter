//! Bind each pending set to its physical project and reconcile exact interrupted writes.
//! Receipts contain hashes only. The editable files remain the authoritative after-image.
use super::{conflict, disk_version, read_optional, write_atomic, SaveTransaction};
use crate::services::project_store::manifest_repository::{manifest_path, read_manifest};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

/// Compare both identifiers before recovery. A moved project must be freshly opened, and a
/// different project at the same location cannot inherit a pending writer's authorization.
pub fn verify_project(root: &Path, expected_id: &str, expected_root: &Path) -> Result<(), String> {
    if expected_id.is_empty()
        || !expected_root.is_absolute()
        || fs::canonicalize(root).ok().as_deref() != Some(expected_root)
        || manifest_path(root).is_symlink()
        || !read_manifest(root)
            .is_ok_and(|manifest| manifest.id == expected_id && manifest.format_version == "1.0.0")
    {
        return Err(
            "save_conflict: The project or its location changed. Reopen it before saving.".into()
        );
    }
    Ok(())
}

/// A shared lock keeps readers out of the interval between two replacements. New projects
/// with no lock yet remain readable on read-only volumes. Retry if a first writer appeared.
pub fn read_consistent<T>(
    root: &Path,
    read: impl FnMut() -> Result<T, String>,
) -> Result<T, String> {
    read_snapshot(root, None, read)
}

/// A renderer that knows its opened folder must never recover a different project on read.
pub fn read_consistent_bound<T>(
    root: &Path,
    project: &str,
    resolved: &Path,
    read: impl FnMut() -> Result<T, String>,
) -> Result<T, String> {
    verify_project(root, project, resolved)?;
    read_snapshot(root, Some((project, resolved)), read)
}

/// Recover under an exclusive lock, then retry the snapshot under a shared one.
fn read_snapshot<T>(
    root: &Path,
    owner: Option<(&str, &Path)>,
    mut read: impl FnMut() -> Result<T, String>,
) -> Result<T, String> {
    let lock = root.join("revisions/.editor-save.lock");
    let pending = || -> Result<bool, String> {
        Ok(root.join("revisions/.pending-editor-save").try_exists().map_err(|e| e.to_string())?
            || root.join("trash/pending.json").try_exists().map_err(|e| e.to_string())?)
    };
    for _ in 0..3 {
        if lock.is_symlink() {
            return Err("Invalid revision lock.".into());
        }
        let guard = match fs::File::open(&lock) {
            Ok(file) => {
                file.lock_shared().map_err(|e| e.to_string())?;
                Some(file)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.to_string()),
        };
        if pending()? {
            drop(guard);
            drop(match owner {
                Some((id, resolved)) => SaveTransaction::begin_bound(root, id, resolved)?,
                None => SaveTransaction::begin(root)?,
            });
            continue;
        }
        if let Some((id, resolved)) = owner {
            verify_project(root, id, resolved)?;
        }
        let result = read();
        if let Some((id, resolved)) = owner {
            verify_project(root, id, resolved)?;
        }
        if guard.is_some() || !lock.try_exists().map_err(|e| e.to_string())? {
            return result;
        }
    }
    Err("The project is still recovering. Retry opening the document.".into())
}

impl SaveTransaction<'_> {
    /// Bind both the preflight and the final publication to the original source.
    pub(in crate::services::project_store) fn check_owner(&self) -> Result<(), String> {
        verify_project(self.root, &self.project_id, &self.resolved)
    }

    /// Hash the ordered row data without the binding itself. The digest detects damage,
    /// not malicious forgery by someone with write access to the whole project.
    pub(super) fn fingerprint(&self) -> Result<String, String> {
        let mut hash = Sha256::new();
        hash.update(self.project_id.as_bytes());
        hash.update(Sha256::digest(self.resolved.as_os_str().as_encoded_bytes()));
        for change in &self.changes {
            let row = serde_json::to_vec(&(&change.relative, &change.before, &change.after))
                .map_err(|e| e.to_string())?;
            hash.update(row);
        }
        Ok(format!("{:x}", hash.finalize()))
    }

    /// Legacy arrays lack the binding. For every generation reject duplicate targets,
    /// owner changes inside a manifest and malformed paths before replacing any data.
    pub(super) fn validate_journal(&self) -> Result<(), String> {
        let first = self.changes.first().ok_or("Empty save journal.")?;
        if let Some(binding) = &first.binding {
            if binding != &self.fingerprint()? {
                return Err("save_conflict: This pending save is damaged or belongs to another project location. Preserve the journal.".into());
            }
        }
        let mut paths = HashSet::new();
        for (i, change) in self.changes.iter().enumerate() {
            let target = self.target(&change.relative)?;
            if (i > 0 && change.binding.is_some()) || !paths.insert(target.clone()) {
                return Err("Invalid or repeated save journal target.".into());
            }
            if change.after.is_none() && (first.binding.is_none() || !self.facts_target(&target)) {
                return Err(conflict());
            }
            if target == manifest_path(self.root) {
                let proposed: crate::models::project_manifest::ProjectManifest =
                    serde_json::from_str(change.after.as_deref().ok_or_else(conflict)?)
                        .map_err(|_| conflict())?;
                if proposed.id != self.project_id || proposed.format_version != "1.0.0" {
                    return Err(conflict());
                }
            }
        }
        Ok(())
    }

    /// Do not consume a journal replaced while the application was preparing its changes.
    pub(super) fn check_journal(&self) -> Result<(), String> {
        let path = self.journal();
        let current = fs::read(&path).map_err(|_| conflict())?;
        let expected = serde_json::to_vec(&self.changes).map_err(|e| e.to_string())?;
        if path.is_symlink() || current != expected {
            return Err(conflict());
        }
        Ok(())
    }

    /// A receipt covers one ordered document snapshot, including the missing-facts marker.
    fn receipt(&self, metadata: &Path, before: &str, after: &str) -> (PathBuf, String) {
        // A stored slash-delimited path and a PathBuf built one component at a time
        // compare equal on Windows but may have different raw byte representations.
        let metadata: PathBuf = metadata.components().collect();
        let key = Sha256::digest(metadata.as_os_str().as_encoded_bytes());
        let path = self.root.join("revisions").join(format!(".replayed-{key:x}"));
        let digest = disk_version(&[
            Some(&self.project_id),
            Some(&self.resolved.to_string_lossy()),
            Some(&metadata.to_string_lossy()),
            Some(before),
            Some(after),
        ]);
        (path, digest)
    }

    /// Record successful recovery before retiring the journal. A later compare/read may have
    /// reconciled the save before the author pressed Retry. Ordinary saves issue no receipt.
    pub(super) fn record_replay(&self) -> Result<(), String> {
        let rows: std::collections::HashMap<_, _> =
            self.changes.iter().map(|row| (row.relative.as_path(), row)).collect();
        for metadata in &self.changes {
            if metadata.before.is_none() {
                continue;
            }
            let path = &metadata.relative;
            let world = path.starts_with("world/entries");
            if !world && !path.starts_with("stories") {
                continue;
            }
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            let Some(body) = rows.get(path.with_extension("md").as_path()) else { continue };
            let mut before = vec![metadata.before.as_deref(), body.before.as_deref()];
            let mut after = vec![metadata.after.as_deref(), body.after.as_deref()];
            if world {
                let facts = rows.get(path.with_extension("facts.jsonl").as_path());
                before.push(facts.and_then(|row| row.before.as_deref()));
                after.push(facts.and_then(|row| row.after.as_deref()));
            }
            let (receipt, digest) =
                self.receipt(path, &disk_version(&before), &disk_version(&after));
            if receipt.is_symlink() {
                return Err(conflict());
            }
            write_atomic(&receipt, digest.as_bytes())?;
        }
        Ok(())
    }

    /// Callers must also compare the submitted text and title with the verified after-image.
    pub fn replayed_version(&self, paths: &[&Path], before: &str, after: &str) -> bool {
        let Some(path) = paths.first().and_then(|path| path.strip_prefix(self.root).ok()) else {
            return false;
        };
        if paths.len() != if path.starts_with("world/entries") { 3 } else { 2 }
            || paths[1] != paths[0].with_extension("md")
            || (paths.len() == 3 && paths[2] != paths[0].with_extension("facts.jsonl"))
        {
            return false;
        }
        let (receipt, expected) = self.receipt(path, before, after);
        !receipt.is_symlink()
            && read_optional(&receipt).is_ok_and(|stored| stored.as_ref() == Some(&expected))
    }
}
