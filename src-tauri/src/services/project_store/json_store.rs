// Implements local project-file behavior for Json store. This layer preserves project
// Markdown, JSON, and JSONL files as the source of truth.
use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use super::atomic_write::write_atomic;

/// Implements the read json operation for Json store.
pub fn read_json<T: DeserializeOwned>(path: impl AsRef<Path>) -> Result<T, String> {
    let content = fs::read_to_string(path).map_err(|err| err.to_string())?;
    serde_json::from_str(&content).map_err(|err| err.to_string())
}

/// Keep a small fixed number of local files in flight per scan. Small folders stay on the
/// caller since worker startup can cost more than reading a handful of cached files.
const READERS: usize = 4;
const PARALLEL_THRESHOLD: usize = 32;

/// Inventory only JSON sidecars. File order is the stable tie breaker for entries with
/// matching display keys. The caller decides whether an invalid sidecar is fatal.
pub(crate) fn read_metadata_folder<T: Send>(
    folder: &Path,
    check: &dyn Fn() -> Result<(), String>,
    read: impl Fn(&Path) -> Result<Option<T>, String> + Sync,
) -> Result<Vec<T>, String> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(folder).map_err(|error| error.to_string())? {
        check()?;
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.extension().is_some_and(|ext| ext == "json") {
            paths.push(path);
        }
    }
    // All children have the same parent. Compare their raw names without reparsing
    // Windows drive prefixes or normalizing path components for every comparison.
    paths.sort_unstable_by(|a, b| a.as_os_str().cmp(b.as_os_str()));
    read_in_order(&paths, check, read)
}

/// A rendezvous per reader keeps each worker at most one file ahead. Only the calling
/// thread invokes the cancellation callback, which can borrow non-thread-safe UI state.
/// Dropping the receivers on failure releases blocked senders before the scoped join.
fn read_in_order<T: Send>(
    paths: &[PathBuf],
    check: &dyn Fn() -> Result<(), String>,
    read: impl Fn(&Path) -> Result<Option<T>, String> + Sync,
) -> Result<Vec<T>, String> {
    ordered_files(paths, check, |path| read(path))
}

/// Share the bounded reader with authorized search jobs. The caller controls eligibility
/// and output order. Worker threads never consult UI state.
pub(crate) fn ordered_files<I: Sync, T: Send>(
    paths: &[I],
    check: &dyn Fn() -> Result<(), String>,
    read: impl Fn(&I) -> Result<Option<T>, String> + Sync,
) -> Result<Vec<T>, String> {
    let mut records = Vec::with_capacity(paths.len());
    if paths.len() < PARALLEL_THRESHOLD {
        for path in paths {
            check()?;
            if let Some(row) = read(path)? {
                records.push(row);
            }
        }
        return Ok(records);
    }
    check()?;
    std::thread::scope(|scope| {
        let read = &read;
        let mut workers = Vec::with_capacity(READERS);
        for lane in 0..READERS {
            let (tx, rx) = std::sync::mpsc::sync_channel(0);
            let worker = std::thread::Builder::new().spawn_scoped(scope, move || {
                for path in paths.iter().skip(lane).step_by(READERS) {
                    if tx.send(read(path)).is_err() {
                        break;
                    }
                }
            });
            // A resource-constrained machine can still read that lane on the caller.
            workers.push(worker.ok().map(|_| rx));
        }
        for (index, path) in paths.iter().enumerate() {
            check()?;
            let row = match &workers[index % READERS] {
                Some(rx) => rx.recv().map_err(|_| "A project file read was interrupted.")??,
                None => read(path)?,
            };
            if let Some(row) = row {
                records.push(row);
            }
        }
        check()?;
        Ok(records)
    })
}

/// Implements the write json operation for Json store.
pub fn write_json<T: Serialize>(path: impl AsRef<Path>, value: &T) -> Result<(), String> {
    let content = serde_json::to_vec_pretty(value).map_err(|err| err.to_string())?;
    write_atomic(path, &content)
}

#[cfg(test)]
#[path = "metadata_read_tests.rs"]
mod metadata_read_tests;
