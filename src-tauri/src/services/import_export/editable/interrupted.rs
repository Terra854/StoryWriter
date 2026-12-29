//! Keep private export fingerprints outside the project. Only a current, explicitly
//! reviewed subset of a registered abandoned directory can be removed.
use super::{backup, regular, Job};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use uuid::Uuid;

const CHANGED: &str =
    "Temporary export changed or could not be verified. Inspect the folder manually.";

/// The receipt records no prose, only the original directory and planned byte digests.
#[derive(Serialize, Deserialize)]
struct Record {
    stage: PathBuf,
    identity: String,
    expected: BTreeMap<PathBuf, String>,
}

/// An exclusive OS lock distinguishes a process exit from an active publisher.
pub(super) struct Lease {
    path: PathBuf,
    stage: PathBuf,
    _file: File,
}
impl Drop for Lease {
    fn drop(&mut self) {
        if matches!(self.stage.try_exists(), Ok(false)) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// Persist the receipt before the first manuscript byte can leave the application.
pub(super) fn track(
    base: &Path,
    stage: &Path,
    expected: BTreeMap<PathBuf, String>,
) -> Result<Lease, String> {
    fs::create_dir_all(base).map_err(|e| e.to_string())?;
    regular(base, true)?;
    let path = base.join(format!("{}.json", Uuid::new_v4()));
    let mut file = File::options()
        .write(true)
        .read(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    file.try_lock().map_err(|_| CHANGED)?;
    let stage = stage.canonicalize().map_err(|_| CHANGED)?;
    let record = Record { identity: backup::directory_id(&stage)?, stage: stage.clone(), expected };
    file.write_all(&serde_json::to_vec(&record).map_err(|e| e.to_string())?)
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(Lease { path, stage, _file: file })
}

/// Caller may only submit a token from the immediately preceding inspection.
#[derive(Deserialize)]
pub struct Request {
    pub parent: String,
    pub remove: Option<String>,
}

/// A failed identity or content check has no removal token.
#[derive(Serialize)]
pub struct Review {
    path: PathBuf,
    files: usize,
    bytes: u64,
    token: Option<String>,
}

/// Walk actual entries without following redirects. Never treat an arbitrary sibling
/// or unplanned file as ours. The empty directories are retired last, non-recursively.
fn inventory(record: &Record, job: &Job) -> Result<(Review, Vec<PathBuf>, Vec<PathBuf>), String> {
    let root = &record.stage;
    if backup::directory_id(root)? != record.identity {
        return Err(CHANGED.into());
    }
    let mut dirs = vec![root.clone()];
    let mut files = Vec::new();
    let mut bytes = 0u64;
    let mut i = 0;
    while i < dirs.len() {
        for item in fs::read_dir(&dirs[i]).map_err(|_| CHANGED)? {
            job.check()?;
            let path = item.map_err(|_| CHANGED)?.path();
            let key = path.strip_prefix(root).map_err(|_| CHANGED)?;
            if let Some(expected) = record.expected.get(key) {
                let size = regular(&path, false)?.len();
                if size > super::MAX_TOTAL {
                    return Err(CHANGED.into());
                }
                let mut hash = Sha256::new();
                let mut file = File::open(&path).map_err(|_| CHANGED)?.take(size + 1);
                if std::io::copy(&mut file, &mut hash).map_err(|_| CHANGED)? != size
                    || &format!("{:x}", hash.finalize()) != expected
                {
                    return Err(CHANGED.into());
                }
                bytes += size;
                files.push(path);
            } else if record.expected.keys().any(|p| p.starts_with(key)) {
                regular(&path, true)?;
                dirs.push(path);
            } else {
                return Err(CHANGED.into());
            }
        }
        i += 1;
    }
    files.sort();
    dirs.sort();
    let data = serde_json::to_vec(&(&record.identity, &files, &dirs, &record.expected))
        .map_err(|_| CHANGED)?;
    let token = Some(format!("{:x}", Sha256::digest(data)));
    Ok((Review { path: root.clone(), files: files.len(), bytes, token }, files, dirs))
}

/// Only examine registered paths in the chosen parent. A name is never proof of ownership.
pub fn review(base: &Path, request: Request, job: &Job) -> Result<Vec<Review>, String> {
    let parent = Path::new(&request.parent)
        .canonicalize()
        .map_err(|_| "Choose an existing export folder.")?;
    let mut rows = vec![];
    let mut removed = false;
    if base.try_exists().map_err(|_| CHANGED)? {
        regular(base, true)?;
        for item in fs::read_dir(base).map_err(|_| CHANGED)? {
            job.check()?;
            let path = item.map_err(|_| CHANGED)?.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            regular(&path, false)?;
            let file = File::options().read(true).write(true).open(&path).map_err(|_| CHANGED)?;
            if file.try_lock().is_err() {
                continue;
            }
            let Ok(record) = serde_json::from_reader::<_, Record>(&file) else { continue };
            if record.stage.parent() != Some(&parent)
                || !record
                    .stage
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with(".storywriter-copy-"))
            {
                continue;
            }
            if matches!(record.stage.try_exists(), Ok(false)) {
                let _ = fs::remove_file(&path);
                continue;
            }
            let Ok((row, files, dirs)) = inventory(&record, job) else {
                job.check()?;
                rows.push(Review { path: record.stage, bytes: 0, files: 0, token: None });
                continue;
            };
            if request.remove.is_some() && request.remove == row.token && !removed {
                job.check()?;
                if backup::directory_id(&record.stage)? != record.identity {
                    return Err(CHANGED.into());
                }
                for file in files {
                    regular(&file, false)?;
                    fs::remove_file(file).map_err(|_| CHANGED)?;
                }
                for dir in dirs.into_iter().rev() {
                    regular(&dir, true)?;
                    fs::remove_dir(dir).map_err(|_| CHANGED)?;
                }
                fs::remove_file(path).map_err(|_| CHANGED)?;
                removed = true;
            } else {
                rows.push(row);
            }
        }
    }
    if request.remove.is_some() && !removed {
        return Err(CHANGED.into());
    }
    Ok(rows)
}

/// Simulate a crash after a subset was written, an unrelated folder and a later edit.
#[test]
fn review_only_abandoned_unchanged_exports() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("records");
    let stage = temp.path().join(".storywriter-copy-trial");
    let sibling = temp.path().join(".storywriter-copy-other");
    fs::create_dir(&stage).unwrap();
    fs::create_dir(&sibling).unwrap();
    let lease = track(
        &base,
        &stage,
        BTreeMap::from([("page.md".into(), format!("{:x}", Sha256::digest(b"saved")))]),
    )
    .unwrap();
    let page = stage.join("page.md");
    fs::write(&page, "saved").unwrap();
    let scan = |remove| {
        review(
            &base,
            Request { parent: temp.path().display().to_string(), remove },
            &Job::default(),
        )
    };
    assert!(scan(None).unwrap().is_empty());
    drop(lease);
    let token = scan(None).unwrap().remove(0).token.unwrap();
    fs::write(&page, "other").unwrap();
    assert!(scan(Some(token.clone())).is_err());
    assert!(page.exists());
    fs::write(&page, "saved").unwrap();
    fs::write(stage.join("stray"), "external").unwrap();
    assert!(scan(Some(token.clone())).is_err());
    fs::remove_file(stage.join("stray")).unwrap();
    assert!(scan(Some(token)).unwrap().is_empty());
    assert!(sibling.exists() && !stage.exists());
}
