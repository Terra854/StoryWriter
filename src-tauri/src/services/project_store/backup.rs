//! Verified, independent copies of saved project sources. The allowlist never traverses
//! model captures, application preferences, credentials, caches or private draft storage.
use super::{atomic_write::SaveTransaction, manifest_repository::read_manifest};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use uuid::Uuid;

/// Device-local scheduling stays separate from the project's portable files.
pub mod schedule;
/// Native directory identity and the free space available to the current user.
mod storage;
/// Physical identity for owned temporary export directories.
pub(crate) use storage::directory_id;

/// The backup envelope is separate from the unchanged project format inside it.
const INDEX: &str = "storywriter.backup.json";
const SEAL: &str = "storywriter.backup.sha256";
const MANIFEST: &str = "storywriter.project.json";
const CHANGED:&str="The saved files changed or failed verification. Choose an intact backup or retry after saving.";
const OCCUPIED: &str = "Destination already exists. Choose a new folder name.";
const REDIRECT: &str =
    "A linked or redirected path cannot be copied. Choose a regular local folder.";

/// The UI acknowledges success only after verification and exclusive publication.
#[derive(Debug, Serialize)]
pub struct CopySummary {
    pub path: String,
    pub project_id: String,
    pub files: usize,
    pub bytes: u64,
    pub available_bytes: Option<u64>,
}

/// The ordered inventory uses portable, slash-separated paths discovered on disk.
/// A supplied index is only compared against this inventory, never used to open files.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct BackupIndex {
    version: u32,
    project_id: String,
    files: Inventory,
}

/// Record both length and hash so same-size damage is detectable.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Record {
    bytes: u64,
    sha256: String,
}
type Inventory = BTreeMap<String, Record>;

/// A filename selected in the desktop cannot redirect publication to another parent.
pub fn destination(parent: &Path, name: &str) -> Result<PathBuf, String> {
    if !parent.is_absolute()
        || name.trim() != name
        || name.is_empty()
        || name.ends_with('.')
        || name.contains(['/', '\\', ':', '\0'])
        || name.chars().any(char::is_control)
    {
        return Err("Choose a new folder name without path separators.".into());
    }
    Ok(parent.join(name))
}

/// Share the same no-follow rule for project layout checks and verified copies.
/// Windows directory junctions are reparse points even when is_symlink() is false.
pub(super) fn redirected(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    meta.is_symlink()
}

/// Never follow symbolic links, including Windows directory junctions.
fn regular_metadata(path: &Path) -> Result<fs::Metadata, String> {
    let meta =
        fs::symlink_metadata(path).map_err(|_| "A required file is missing or unreadable.")?;
    if redirected(&meta) || !(meta.is_file() || meta.is_dir()) {
        return Err(REDIRECT.into());
    }
    Ok(meta)
}

/// A nested publication would invalidate a previously verified backup, including when
/// the chosen location is inside its project payload or reached through a directory alias.
fn protect_envelopes(parent: &Path) -> Result<(), String> {
    for ancestor in parent.ancestors() {
        for marker in [INDEX, SEAL] {
            match fs::symlink_metadata(ancestor.join(marker)) {
                Ok(_) => return Err("Choose a destination outside existing backup folders.".into()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => {
                    return Err("Cannot verify the destination folder. Check permissions.".into())
                }
            }
        }
    }
    Ok(())
}

/// Validate both endpoints before any project lock can create files or recover a pending save.
pub(crate) fn endpoints(source: &Path, target: &Path) -> Result<(PathBuf, PathBuf), String> {
    if !source.is_absolute() || !target.is_absolute() || !regular_metadata(source)?.is_dir() {
        return Err("Choose a local source and destination folder.".into());
    }
    let source = source.canonicalize().map_err(|_| "Source folder is unavailable.")?;
    let parent = target
        .parent()
        .ok_or("Choose a destination folder.")?
        .canonicalize()
        .map_err(|_| "Choose an existing destination parent.")?;
    protect_envelopes(&parent)?;
    let name = target.file_name().and_then(|s| s.to_str()).ok_or("Choose a new folder name.")?;
    let target = destination(&parent, name)?;
    // A typed path can differ in case even on a case-insensitive local volume.
    // Compare complete components so a neighbouring folder such as Book Two is allowed.
    let overlaps = target.starts_with(&source) || source.starts_with(&target);
    #[cfg(any(windows, target_os = "macos"))]
    let overlaps = overlaps || {
        let folded = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
        let (src, dst) = (folded(&source), folded(&target));
        dst.starts_with(&src) || src.starts_with(&dst)
    };
    if overlaps {
        return Err("Choose a destination outside the source folder.".into());
    }
    match fs::symlink_metadata(&target) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((source, target)),
        _ => Err(OCCUPIED.into()),
    }
}

/// Descend only into known canonical storage, even when private trees contain valid Markdown.
fn allowed(path: &str, directory: bool) -> bool {
    let parts = path.split('/').collect::<Vec<_>>();
    if directory {
        return match parts.as_slice() {
            ["stories" | "world" | "ai" | "revisions" | "timeline" | "trash"]
            | ["stories", _]
            | ["stories", _, "manuscript"]
            | ["world", "entries"]
            | ["revisions", "patches" | "repair" | "milestones"] => true,
            ["trash", id] => Uuid::parse_str(id).is_ok(),
            _ => false,
        };
    }
    match parts.as_slice() {
        [MANIFEST | "calendar.json" | "planning.json"]
        | ["world", "categories.json" | "retired-entry-ids.json"]
        | ["timeline", "events.jsonl"]
        | ["ai", "continuity-issue-states.json" | "writing-guides.json"]
        | ["stories", _, "story.json" | "outline.json" | "publication.json"]
        | ["revisions", "manifest.jsonl" | "imports.json" | "editorial.json"]
        | ["trash", "retired.json"] => true,
        ["stories", _, "manuscript", file] => file.ends_with(".md") || file.ends_with(".json"),
        ["world", "entries", file] => {
            file.ends_with(".md") || file.ends_with(".json") || file.ends_with(".facts.jsonl")
        }
        ["revisions", "patches", file] => {
            file.ends_with(".md") || file.ends_with(".world.json") || file.ends_with(".scene.json")
        }
        ["revisions", "repair", file] => file.ends_with(".jsonl"),
        // Milestones are immutable captures, not an arbitrary JSON export folder.
        ["revisions", "milestones", file] => file
            .strip_suffix(".json")
            .is_some_and(|id| Uuid::parse_str(id).is_ok_and(|uuid| uuid.to_string() == id)),
        ["trash", id, file] => {
            Uuid::parse_str(id).is_ok()
                && (*file == "item.json"
                    || file.strip_suffix(".bin").is_some_and(|n| n.parse::<u64>().is_ok()))
        }
        _ => false,
    }
}

/// Stream large histories in constant memory. Preserve bytes exactly, including damaged lines.
fn record(path: &Path) -> Result<Record, String> {
    let mut file =
        File::open(path).map_err(|_| "Cannot read a saved file. Check file permissions.")?;
    let mut buffer = [0u8; 32 * 1024];
    let mut digest = Sha256::new();
    let mut bytes = 0u64;
    loop {
        let count = file.read(&mut buffer).map_err(|_| "Cannot read a saved file.")?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
        bytes += count as u64;
    }
    Ok(Record { bytes, sha256: format!("{:x}", digest.finalize()) })
}

/// An ordinary backup includes only deletion payloads verified against the retirement ledger.
fn inventory(root: &Path, strict: bool) -> Result<Inventory, String> {
    let protected = crate::services::document_store::trash::backup_files(root)?;
    scan(root, strict, Some(&protected))
}

/// Fresh enumeration catches extra, missing and replaced files. Strict mode also rejects
/// unrecognized payload paths instead of silently dropping them during a restore.
/// Rescue bypasses the ledger so even an interrupted deletion can be inspected independently.
fn scan(
    root: &Path,
    strict: bool,
    protected: Option<&std::collections::BTreeSet<String>>,
) -> Result<Inventory, String> {
    if !regular_metadata(root)?.is_dir() {
        return Err("Missing project folder.".into());
    }
    let mut pending = vec![String::new()];
    let mut files = Inventory::new();
    while let Some(prefix) = pending.pop() {
        for entry in
            fs::read_dir(root.join(&prefix)).map_err(|_| "A saved folder is unreadable.")?
        {
            let entry = entry.map_err(|_| "Cannot list the saved files.")?;
            let name =
                entry.file_name().into_string().map_err(|_| "A filename is not valid Unicode.")?;
            let meta = regular_metadata(&entry.path())?;
            if name.contains(['\\', ':']) || name.ends_with(['.', ' ']) {
                return Err("Unsupported project filename.".into());
            }
            let key = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
            let unlisted_payload = key.starts_with("trash/")
                && key != "trash/retired.json"
                && protected.is_some_and(|items| {
                    if meta.is_dir() {
                        !items.contains(&format!("{key}/item.json"))
                    } else {
                        !items.contains(&key)
                    }
                });
            if !allowed(&key, meta.is_dir()) || unlisted_payload {
                if strict {
                    return Err(CHANGED.into());
                }
                continue;
            }
            if meta.is_dir() {
                pending.push(key);
            } else {
                files.insert(key, record(&entry.path())?);
            }
        }
    }
    if !files.contains_key(MANIFEST) {
        return Err("Select a StoryWriter project folder.".into());
    }
    Ok(files)
}

/// A legitimate project is identified by its original UUID and unchanged project format.
fn identity(root: &Path) -> Result<String, String> {
    if !regular_metadata(&root.join(MANIFEST))?.is_file() {
        return Err("Missing project manifest.".into());
    }
    let manifest = read_manifest(root).map_err(|_| "Invalid project manifest.")?;
    if manifest.format_version != "1.0.0" || Uuid::parse_str(&manifest.id).is_err() {
        return Err("Unsupported or invalid project identity.".into());
    }
    Ok(manifest.id)
}

/// Create a unique file, write and flush it before declaring it part of a checked copy.
fn write_new(path: &Path, mut source: impl Read) -> Result<(), String> {
    let mut file =
        OpenOptions::new().create_new(true).write(true).open(path).map_err(|_| {
            "Could not create a backup file. Check permissions and available space."
        })?;
    std::io::copy(&mut source, &mut file)
        .and_then(|_| file.flush())
        .and_then(|_| file.sync_all())
        .map_err(|_| "Could not write the whole copy. Check available space.".to_string())
}

/// Reopen only paths derived from the source scan. Revalidate every parent component
/// before opening the source to detect a redirect introduced after enumeration.
fn copy_file(root: &Path, key: &str, target: &Path) -> Result<(), String> {
    let source = root.join(key);
    if source.canonicalize().map_err(|_| CHANGED)? != source
        || !regular_metadata(&source)?.is_file()
    {
        return Err(REDIRECT.into());
    }
    fs::create_dir_all(target.parent().ok_or(CHANGED)?)
        .map_err(|_| "Cannot create the destination structure.")?;
    write_new(target, File::open(source).map_err(|_| CHANGED)?)
}

/// Write to a private unique sibling, verify its full inventory, then publish exclusively.
/// On a failed operation only our own unpublished staging tree is eligible for cleanup.
pub(crate) fn publish(
    target: &Path,
    build: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let parent = target.parent().ok_or(OCCUPIED)?;
    let stage = parent.join(format!(".storywriter-copy-{}", Uuid::new_v4()));
    fs::create_dir(&stage).map_err(|_| "Cannot create a new folder here. Check permissions.")?;
    let result = build(&stage).and_then(|()| publish_exclusive(&stage, target));
    if result.is_err() {
        let _ = fs::remove_dir_all(&stage);
    }
    result
}

/// MoveFileW has no replace flag. std::fs::rename can replace a racing empty directory
/// on Windows, including after a successful destination preflight.
#[cfg(windows)]
fn publish_exclusive(stage: &Path, target: &Path) -> Result<(), String> {
    super::atomic_write::move_new(stage, target).map_err(|_| {
        "Could not publish the copy. Check permissions and choose a new folder name.".into()
    })
}

/// A plain Unix rename could replace an empty directory created after the initial check.
/// The native exclusive variants atomically guarantee no replacement on supported desktops.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn publish_exclusive(stage: &Path, target: &Path) -> Result<(), String> {
    use std::{
        ffi::{c_char, c_int, c_uint, CString},
        os::unix::ffi::OsStrExt,
    };
    let from = CString::new(stage.as_os_str().as_bytes()).map_err(|_| "Invalid staging folder.")?;
    let to =
        CString::new(target.as_os_str().as_bytes()).map_err(|_| "Invalid destination folder.")?;
    #[cfg(target_os = "linux")]
    unsafe extern "C" {
        fn renameat2(
            from_fd: c_int,
            from: *const c_char,
            to_fd: c_int,
            to: *const c_char,
            flags: c_uint,
        ) -> c_int;
    }
    #[cfg(target_os = "macos")]
    unsafe extern "C" {
        fn renamex_np(from: *const c_char, to: *const c_char, flags: c_uint) -> c_int;
    }
    // SAFETY: both C strings remain alive through this single call. Paths are absolute.
    // Linux uses AT_FDCWD and RENAME_NOREPLACE. macOS uses RENAME_EXCL.
    let result = unsafe {
        #[cfg(target_os = "linux")]
        {
            renameat2(-100, from.as_ptr(), -100, to.as_ptr(), 1)
        }
        #[cfg(target_os = "macos")]
        {
            renamex_np(from.as_ptr(), to.as_ptr(), 4)
        }
    };
    if result != 0 {
        return Err("Could not publish the copy without replacing a folder.".into());
    }
    Ok(())
}

/// Fail closed on platforms without a tested exclusive directory rename.
#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn publish_exclusive(_: &Path, _: &Path) -> Result<(), String> {
    Err("Exclusive directory publication is unavailable on this platform.".into())
}

/// The seal protects the exact index bytes against accidental damage. It does not assert
/// authorship. Every recorded digest and path must also match independently scanned files.
fn verify(folder: &Path) -> Result<BackupIndex, String> {
    let index = folder.join(INDEX);
    let seal = folder.join(SEAL);
    for entry in fs::read_dir(folder).map_err(|_| CHANGED)? {
        let entry = entry.map_err(|_| CHANGED)?;
        if !matches!(entry.file_name().to_str(), Some(INDEX | SEAL | "project")) {
            return Err(CHANGED.into());
        }
        regular_metadata(&entry.path())?;
    }
    let bytes = storage::bounded_read(&index, 64 * 1024 * 1024)?;
    if storage::bounded_read(&seal, 64)? != format!("{:x}", Sha256::digest(&bytes)).as_bytes() {
        return Err(CHANGED.into());
    }
    let expected: BackupIndex = serde_json::from_slice(&bytes).map_err(|_| CHANGED)?;
    let project = folder.join("project");
    let files = inventory(&project, true)?;
    if expected.version != 1
        || expected.files != files
        || expected.project_id != identity(&project)?
    {
        return Err(CHANGED.into());
    }
    // Return the scanned keys, never the deserialized path strings.
    Ok(BackupIndex { files, ..expected })
}

/// Bind a response to the user-selected spelling of the path, not a Windows verbatim path.
fn summary(path: &Path, index: &BackupIndex) -> CopySummary {
    CopySummary {
        path: path.to_string_lossy().into_owned(),
        project_id: index.project_id.clone(),
        files: index.files.len(),
        bytes: index.files.values().map(|f| f.bytes).sum(),
        available_bytes: storage::available(path),
    }
}

/// Save one independent version. Existing backups are never reused, rotated or pruned.
pub fn create_backup(root: &Path, destination: &Path) -> Result<CopySummary, String> {
    create_bound_backup(root, destination, None, |_, _| Ok(()))
}

/// Pin the open workspace before recovery can reconcile any interrupted project writes.
pub fn create_reviewed_backup(
    root: &Path,
    destination: &Path,
    project: &str,
    resolved: &Path,
) -> Result<CopySummary, String> {
    create_bound_backup(root, destination, Some((project, resolved)), |_, _| Ok(()))
}

/// The scheduled writer records the verified staging identity before the exclusive rename.
fn create_bound_backup(
    root: &Path,
    destination: &Path,
    expected: Option<(&str, &Path)>,
    prepare: impl FnOnce(&Path, &BackupIndex) -> Result<(), String>,
) -> Result<CopySummary, String> {
    let (source, target) = endpoints(root, destination)?;
    let project_id = identity(&source)?;
    if expected.is_some_and(|(id, resolved)| id != project_id || resolved != source) {
        return Err("The project changed. Reopen it before backing up.".into());
    }
    // Recovery may read or create files in these locations before the full inventory.
    for relative in [
        "revisions",
        "revisions/.editor-save.lock",
        "revisions/.pending-editor-save",
        "trash",
        "trash/pending.json",
    ] {
        let path = source.join(relative);
        match fs::symlink_metadata(&path) {
            Ok(_) => {
                regular_metadata(&path)?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(CHANGED.into()),
        }
    }
    let _lock = SaveTransaction::begin_bound(&source, &project_id, &source).map_err(|_| {
        "Cannot reconcile an interrupted save. Repair the project or make a rescue copy first."
    })?;
    if identity(&source)? != project_id || root.canonicalize().map_err(|_| CHANGED)? != source {
        return Err(CHANGED.into());
    }
    let index = BackupIndex { version: 1, project_id, files: inventory(&source, false)? };
    storage::check_space(target.parent().ok_or(CHANGED)?, &index)?;
    publish(&target, |stage| {
        let payload = stage.join("project");
        for key in index.files.keys() {
            copy_file(&source, key, &payload.join(key))?;
        }
        let bytes = serde_json::to_vec_pretty(&index).map_err(|_| CHANGED)?;
        write_new(&stage.join(INDEX), bytes.as_slice())?;
        write_new(&stage.join(SEAL), format!("{:x}", Sha256::digest(&bytes)).as_bytes())?;
        if verify(stage)? != index || inventory(&source, false)? != index.files {
            return Err(CHANGED.into());
        }
        prepare(stage, &index)?;
        if identity(&source)? != index.project_id
            || endpoints(root, destination)? != (source.clone(), target.clone())
        {
            return Err(CHANGED.into());
        }
        Ok(())
    })?;
    Ok(summary(destination, &index))
}

/// Restoration is independent of the original project. Verify before and after copying,
/// preserving its UUID and all authored bytes without touching any open workspace.
pub fn restore_backup(backup: &Path, destination: &Path) -> Result<CopySummary, String> {
    let (source, target) = endpoints(backup, destination)?;
    let index = verify(&source)?;
    storage::check_space(target.parent().ok_or(CHANGED)?, &index)?;
    publish(&target, |stage| {
        for key in index.files.keys() {
            copy_file(&source.join("project"), key, &stage.join(key))?;
        }
        if inventory(stage, true)? != index.files || verify(&source)? != index {
            return Err(CHANGED.into());
        }
        Ok(())
    })?;
    Ok(summary(destination, &index))
}

/// For divergent journal inspection only. No project lock, recovery replay or source write.
/// Keep pending records outside their replay paths so opening this copy cannot apply them.
pub fn rescue_copy(root: &Path, destination: &Path) -> Result<(), String> {
    let (source, target) = endpoints(root, destination)?;
    let files = scan(&source, false, None)?;
    publish(&target, |stage| {
        for key in files.keys() {
            copy_file(&source, key, &stage.join(key))?;
        }
        for key in ["revisions/.pending-editor-save", "trash/pending.json"] {
            let path = source.join(key);
            if path.try_exists().map_err(|_| CHANGED)? {
                let output = stage.join(".rescue").join(path.file_name().ok_or(CHANGED)?);
                copy_file(&source, key, &output)?;
                if record(&path)? != record(&output)? {
                    return Err(CHANGED.into());
                }
            }
        }
        if scan(stage, false, None)? != files || scan(&source, false, None)? != files {
            return Err(CHANGED.into());
        }
        Ok(())
    })
}

#[cfg(test)]
#[path = "backup_tests.rs"]
mod tests;
