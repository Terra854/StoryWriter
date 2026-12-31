//! Desktop library changes bind the opened project and reviewed file before publication.
//! Trusted internal callers still use the ordinary journal and source validation.
use super::edit_world_entries::tab::owner;
use crate::models::document_store_edit_manuscript_text::SaveGuard;
use crate::services::project_store::atomic_write::{
    check_version, disk_version, read_optional, SaveTransaction,
};
use std::{fs, path::Path};

/// A reviewed decision must not recover another writer's pending change before comparing it.
pub(super) fn begin<'a>(
    root: &'a Path,
    guard: Option<&SaveGuard>,
) -> Result<SaveTransaction<'a>, String> {
    match guard {
        Some(guard) => {
            let (id, resolved) = owner(guard)?;
            SaveTransaction::begin_review(root, id, resolved)
        }
        None => SaveTransaction::begin(root),
    }
}

/// A missing expectation must never be treated as an instruction to overwrite the current file.
pub(super) fn check(guard: Option<&SaveGuard>, bytes: Option<&str>) -> Result<(), String> {
    if let Some(guard) = guard {
        let expected = guard
            .expected_disk_version
            .as_deref()
            .ok_or("Reopen the project to review the latest library.")?;
        check_version(Some(expected), &disk_version(&[bytes]))?;
    }
    Ok(())
}

/// Reject redirected files and directories, including dangling links, before reading content.
pub(super) fn read(root: &Path, relative: &str) -> Result<Option<String>, String> {
    let path = root.join(relative);
    let canonical = root.canonicalize().map_err(|_| "Project folder is unavailable.")?;
    let mut part = root.to_path_buf();
    for name in Path::new(relative).components() {
        part.push(name);
        if part.is_symlink() {
            return Err("Invalid link in world library.".into());
        }
    }
    if path.try_exists().map_err(|_| "Cannot read the world library.")?
        && (!path.is_file()
            || fs::canonicalize(&path).map_err(|_| "Invalid world library path.")?
                != canonical.join(relative))
    {
        return Err("Invalid world library path.".into());
    }
    read_optional(&path)
}
