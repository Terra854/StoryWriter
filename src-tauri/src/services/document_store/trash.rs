//! Durable project-local deleted work, with owner validation before restoring bytes.
use crate::models::document_store_edit_manuscript_text::SaveGuard;
use crate::models::{project_manifest::ProjectManifest, project_workspace::ProjectWorkspace};
use crate::services::project_store::{
    atomic_write::{read_optional, write_atomic, write_new_atomic, SaveTransaction},
    manifest_repository::read_manifest,
    project_lifecycle::{now_rfc3339, read_workspace},
    workspace_state::{WorkspaceState, WorkspaceStateTab},
};
use crate::services::world_store::edit_world_entries::tab::{owner, review_locked};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;

/// Select a surviving open tab before attempting to append another fallback from the tree.
/// Unavailable tabs still have stable owners, so preserve their slots and qualified identity.
pub(crate) fn select_survivor(manifest: &mut ProjectManifest, state: &mut WorkspaceState) -> bool {
    let selected = state
        .open_tabs
        .iter()
        .find(|tab| state.active_tab_id.is_some() && tab_id(tab) == state.active_tab_id)
        .or_else(|| state.open_tabs.iter().find(|tab| tab_id(tab).is_some()));
    state.active_tab_id = selected.and_then(tab_id);
    let Some(tab) = selected else {
        return false;
    };
    if tab.kind == "manuscript" {
        manifest.active_story_id = Some(tab.story_id.clone());
        manifest.active_document_id = Some(tab.document_id.clone());
    } else {
        manifest.active_story_id = None;
        manifest.active_document_id = None;
    }
    true
}

/// Missing owner keys must not produce an active tab with an empty path.
fn tab_id(tab: &WorkspaceStateTab) -> Option<String> {
    match tab.kind.as_str() {
        "world_entry" => tab
            .entry_id
            .as_deref()
            .filter(|id| !id.is_empty())
            .map(|id| format!("world-entry:{id}")),
        "manuscript" if !tab.story_id.is_empty() && !tab.document_id.is_empty() => {
            Some(format!("{}:{}", tab.story_id, tab.document_id))
        }
        _ => None,
    }
}

/// The retirement ledger binds an opaque operation ID to the exact original owner.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeletedItem {
    pub id: String,
    pub project_id: String,
    pub kind: String,
    pub story_id: Option<String>,
    pub target_id: String,
    pub title: String,
    pub deleted_at: String,
    digest: String,
    restored: bool,
}

/// Read without acquiring a second lock during creation or import.
pub(super) fn index(root: &Path) -> Result<Vec<DeletedItem>, String> {
    read_index(root).map(|(_, items)| items)
}

/// Prevent backup of a partially reconciled operation.
pub fn ensure_settled(root: &Path) -> Result<(), String> {
    if root.join(PENDING).try_exists().map_err(|e| e.to_string())? {
        return Err("Pending deletion or restore. Reopen this project before backing up.".into());
    }
    Ok(())
}

/// Immutable list of protected files. Payload names are generated locally by index.
/// No project-supplied path is ever used as the name of an archive file.
#[derive(Serialize, Deserialize)]
struct Snapshot {
    owner: DeletedItem,
    files: Vec<ProtectedFile>,
    directories: Vec<String>,
}

/// Byte digests include line endings and preserve unknown or binary story files.
#[derive(Serialize, Deserialize)]
struct ProtectedFile {
    path: String,
    digest: String,
}

/// A crash while deleting rolls back. A crash restoring verified work rolls forward.
/// Each control file is reconciled only if it still matches a recorded side.
#[derive(Serialize, Deserialize)]
struct Pending {
    restoring: bool,
    item: DeletedItem,
    changes: Vec<Control>,
}

/// Both manifest and open-tab state participate in the same publication decision.
#[derive(Serialize, Deserialize)]
struct Control {
    path: String,
    before: Option<String>,
    after: String,
}

const LEDGER: &str = "trash/retired.json";
const PENDING: &str = "trash/pending.json";
const MANIFEST: &str = "storywriter.project.json";
const SESSION: &str = "workspace-state.json";
const WORLD_IDS: &str = "world/retired-entry-ids.json";
const CORRUPT: &str = "Deleted work failed identity or integrity checks. Preserve the project trash folder and recover from a verified copy.";
const OCCUPIED: &str =
    "Restore path is occupied. Move the existing item to a safe location and retry.";

/// Reject links and junctions at every component, including a redirected trash folder.
fn local(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let canonical = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let mut path = canonical;
    for part in relative.split('/') {
        if part.is_empty() || matches!(part, "." | "..") || part.contains(['\\', ':', '\0']) {
            return Err(CORRUPT.into());
        }
        path.push(part);
        match fs::symlink_metadata(&path) {
            Ok(info)
                if info.is_symlink()
                    || fs::canonicalize(&path).map_err(|e| e.to_string())? != path =>
            {
                return Err("Unsafe link in deleted work path.".into())
            }
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(path)
}

/// Only ordinary one-component source IDs and UUID archive IDs are addressable.
fn valid_id(id: &str) -> bool {
    !id.is_empty() && !matches!(id, "." | "..") && !id.contains(['/', '\\', ':', '\0'])
}

/// Verify the complete owner set, including the reserved facts path even if no facts exist.
fn locations(item: &DeletedItem) -> Result<Vec<String>, String> {
    let id = &item.target_id;
    if !valid_id(id) || Uuid::parse_str(&item.id).is_err() {
        return Err(CORRUPT.into());
    }
    Ok(match (item.kind.as_str(), item.story_id.as_deref()) {
        ("story", None) => vec![format!("stories/{id}")],
        ("manuscript", Some(story)) if valid_id(story) => vec![
            format!("stories/{story}/manuscript/{id}.md"),
            format!("stories/{story}/manuscript/{id}.json"),
        ],
        ("world_entry", None) => vec![
            format!("world/entries/{id}.md"),
            format!("world/entries/{id}.json"),
            format!("world/entries/{id}.facts.jsonl"),
        ],
        _ => return Err(CORRUPT.into()),
    })
}

/// Collect the complete tree, including empty directories. Never follow a project symlink.
fn tree(
    root: &Path,
    relative: String,
    files: &mut Vec<String>,
    dirs: &mut Vec<String>,
) -> Result<(), String> {
    let path = local(root, &relative)?;
    if path.is_file() {
        files.push(relative);
        return Ok(());
    }
    if !path.is_dir() {
        return Err("A source is unavailable. No files were removed.".into());
    }
    dirs.push(relative.clone());
    for child in fs::read_dir(path).map_err(|e| e.to_string())? {
        let name = child
            .map_err(|e| e.to_string())?
            .file_name()
            .into_string()
            .map_err(|_| "Unsupported story filename.")?;
        tree(root, format!("{relative}/{name}"), files, dirs)?;
    }
    Ok(())
}

/// Hash exact bytes, including an empty saved note.
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Hold both original control files and the project lock from lookup through removal.
pub(crate) struct Deletion<'a> {
    root: &'a Path,
    _lock: SaveTransaction<'a>,
    manifest: String,
    session: Option<String>,
    world_guard: Option<SaveGuard>,
}

impl<'a> Deletion<'a> {
    /// Take the same writer lock as manuscript saves before looking up any source.
    pub(crate) fn begin(root: &'a Path) -> Result<Self, String> {
        Self::locked(root, SaveTransaction::begin(root)?, None)
    }

    /// Acquire the original owner's lock before inspecting a reviewed world entry.
    pub(crate) fn begin_reviewed_world(root: &'a Path, guard: &SaveGuard) -> Result<Self, String> {
        let (id, resolved) = owner(guard)?;
        let lock = SaveTransaction::begin_review(root, id, resolved)?;
        Self::locked(root, lock, Some(guard.clone()))
    }

    /// The session and manifest are read only after the appropriate lock is acquired.
    fn locked(
        root: &'a Path,
        lock: SaveTransaction<'a>,
        world_guard: Option<SaveGuard>,
    ) -> Result<Self, String> {
        let manifest =
            read_optional(&local(root, MANIFEST)?)?.ok_or("Missing project manifest.")?;
        let session = read_optional(&local(root, SESSION)?)?;
        Ok(Self { root, _lock: lock, manifest, session, world_guard })
    }

    /// Recheck the three-file snapshot immediately before granting removal authority.
    fn check_world(&self, target: &str) -> Result<(), String> {
        use crate::services::project_store::atomic_write::{check_version, verify_project};
        if let Some(guard) = &self.world_guard {
            let (id, resolved) = owner(guard)?;
            let expected = guard
                .expected_disk_version
                .as_deref()
                .ok_or("Review the entry before deleting it.")?;
            verify_project(self.root, id, resolved)?;
            let snapshot = review_locked(self.root, id, target)?;
            check_version(Some(expected), &snapshot.disk_version)?;
        }
        Ok(())
    }

    /// Return the exact manifest version the journal will protect.
    pub(crate) fn manifest(&self) -> Result<ProjectManifest, String> {
        serde_json::from_str(&self.manifest).map_err(|e| e.to_string())
    }

    /// Refuse to discard a damaged session when computing tab removal.
    pub(crate) fn session(&self) -> Result<WorkspaceState, String> {
        self.session
            .as_ref()
            .map(|s| {
                serde_json::from_str(s)
                    .map_err(|_| "Repair the damaged tab session before deleting work.".to_string())
            })
            .unwrap_or_else(|| Ok(WorkspaceState::default()))
    }

    /// Stage and verify every payload before the journal grants permission to remove a file.
    pub(crate) fn remove(
        &self,
        kind: &str,
        story: Option<&str>,
        target: &str,
        title: &str,
        manifest: &ProjectManifest,
        state: &WorkspaceState,
    ) -> Result<(), String> {
        let root = self.root;
        self.check_world(target)?;
        let mut item = DeletedItem {
            id: Uuid::new_v4().to_string(),
            project_id: manifest.id.clone(),
            kind: kind.into(),
            story_id: story.map(str::to_owned),
            target_id: target.into(),
            title: title.into(),
            deleted_at: now_rfc3339(),
            digest: String::new(),
            restored: false,
        };
        let mut paths = Vec::new();
        let mut directories = Vec::new();
        for path in locations(&item)? {
            if kind == "world_entry"
                && path.ends_with(".facts.jsonl")
                && !local(root, &path)?.try_exists().map_err(|e| e.to_string())?
            {
                continue;
            }
            tree(root, path, &mut paths, &mut directories)?;
        }
        let archive = local(root, &format!("trash/{}", item.id))?;
        fs::create_dir_all(archive.parent().ok_or(CORRUPT)?).map_err(|e| e.to_string())?;
        fs::create_dir(&archive).map_err(|e| e.to_string())?;
        let mut files = Vec::new();
        for (i, path) in paths.into_iter().enumerate() {
            let bytes = fs::read(local(root, &path)?).map_err(|e| e.to_string())?;
            write_new_atomic(&archive.join(format!("{i}.bin")), &bytes)?;
            files.push(ProtectedFile { path, digest: digest(&bytes) });
        }
        let snapshot = Snapshot { owner: item.clone(), files, directories };
        let raw = serde_json::to_vec_pretty(&snapshot).map_err(|e| e.to_string())?;
        write_new_atomic(&archive.join("item.json"), &raw)?;
        item.digest = digest(&raw);
        let protected = verified(root, &item)?;
        let mut changes = vec![
            control(MANIFEST, Some(self.manifest.clone()), manifest)?,
            control(SESSION, self.session.clone(), state)?,
        ];
        if kind == "world_entry" {
            let original = read_optional(&local(root, WORLD_IDS)?)?;
            let mut ids: BTreeSet<String> =
                serde_json::from_str(original.as_deref().unwrap_or("[]"))
                    .map_err(|_| "Unreadable world identity ledger.")?;
            ids.insert(target.into());
            changes.push(control(WORLD_IDS, original, &ids)?);
        }
        let (before, mut ledger) = read_index(root)?;
        ledger.push(item.clone());
        changes.push(control(LEDGER, before, &ledger)?);
        let pending = Pending { restoring: false, item, changes };
        self.check_world(target)?;
        start(root, &pending)?;
        #[cfg(test)]
        recovery_tests::boundary();
        let result =
            remove_sources(root, &protected).and_then(|_| publish_controls(root, &pending, true));
        if let Err(reason) = result {
            if let Err(recovery) = recover_pending_locked(root) {
                return Err(format!(
                    "Deletion interrupted. A protected copy remains in trash/{}. \
                     Reopen to retry. {reason} {recovery}",
                    pending.item.id,
                ));
            }
            return Err(format!(
                "Deletion cancelled. The saved item was preserved. Close locked files and retry. {reason}"
            ));
        }
        Ok(())
    }
}

/// Only copied files may be removed. Recheck bytes immediately before each removal.
/// Removing empty directories individually preserves files added during the operation.
fn remove_sources(root: &Path, snapshot: &Snapshot) -> Result<(), String> {
    for file in &snapshot.files {
        let path = local(root, &file.path)?;
        if digest(&fs::read(&path).map_err(|e| e.to_string())?) != file.digest {
            return Err("Source changed during deletion.".into());
        }
        fs::remove_file(path).map_err(|e| e.to_string())?;
        #[cfg(test)]
        recovery_tests::boundary();
    }
    for name in snapshot.directories.iter().rev() {
        fs::remove_dir(local(root, name)?).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Bind archive metadata, source identity and every payload before touching live files.
fn verified(root: &Path, item: &DeletedItem) -> Result<Snapshot, String> {
    let paths = locations(item)?;
    if item.project_id != read_manifest(root)?.id || item.restored {
        return Err(CORRUPT.into());
    }
    let bytes =
        fs::read(local(root, &format!("trash/{}/item.json", item.id))?).map_err(|_| CORRUPT)?;
    if digest(&bytes) != item.digest {
        return Err(CORRUPT.into());
    }
    let snapshot: Snapshot = serde_json::from_slice(&bytes).map_err(|_| CORRUPT)?;
    let mut owner = item.clone();
    owner.digest.clear();
    if owner != snapshot.owner || snapshot.files.is_empty() {
        return Err(CORRUPT.into());
    }
    let story = item.kind == "story";
    let prefix = format!("{}/", paths[0]);
    let metadata = if story { format!("{}story.json", prefix) } else { paths[1].clone() };
    let mut seen = BTreeSet::new();
    for folder in &snapshot.directories {
        if !story || !(folder == &paths[0] || folder.starts_with(&prefix)) {
            return Err(CORRUPT.into());
        }
        local(root, folder)?;
    }
    for (i, file) in snapshot.files.iter().enumerate() {
        if !seen.insert(file.path.clone())
            || !(if story { file.path.starts_with(&prefix) } else { paths.contains(&file.path) })
        {
            return Err(CORRUPT.into());
        }
        local(root, &file.path)?;
        let data = payload(root, item, i, file)?;
        if file.path == metadata {
            let value: serde_json::Value = serde_json::from_slice(&data).map_err(|_| CORRUPT)?;
            let valid = match item.kind.as_str() {
                "story" => value["project_id"] == item.project_id,
                "world_entry" => {
                    value["project_id"] == item.project_id && value["notes_path"] == paths[0]
                }
                _ => {
                    value["story_id"].as_str() == item.story_id.as_deref()
                        && value["metadata_path"] == paths[1]
                        && value["content_path"] == paths[0]
                }
            };
            if !valid || value["id"] != item.target_id {
                return Err(CORRUPT.into());
            }
        }
    }
    if !seen.contains(&metadata) || (!story && !seen.contains(&paths[0])) {
        return Err(CORRUPT.into());
    }
    Ok(snapshot)
}

/// Recheck the actual bytes read for publication, including on a second recovery attempt.
fn payload(
    root: &Path,
    item: &DeletedItem,
    i: usize,
    file: &ProtectedFile,
) -> Result<Vec<u8>, String> {
    let data =
        fs::read(local(root, &format!("trash/{}/{i}.bin", item.id))?).map_err(|_| CORRUPT)?;
    if digest(&data) != file.digest {
        return Err(CORRUPT.into());
    }
    Ok(data)
}

/// Publish a complete source only to a vacant path. A restart may encounter a file
/// from the same interrupted operation, which is accepted only on exact byte equality.
fn put_sources(
    root: &Path,
    item: &DeletedItem,
    snapshot: &Snapshot,
    retry: bool,
) -> Result<(), String> {
    for folder in &snapshot.directories {
        let path = local(root, folder)?;
        if retry && path.is_dir() {
            continue;
        }
        fs::create_dir(path).map_err(|e| format!("Could not create {folder}. {OCCUPIED} {e}"))?;
    }
    for (i, file) in snapshot.files.iter().enumerate() {
        let path = local(root, &file.path)?;
        let bytes = payload(root, item, i, file)?;
        if retry && path.try_exists().map_err(|e| e.to_string())? {
            if fs::read(&path).map_err(|e| e.to_string())? != bytes {
                return Err(format!("{OCCUPIED} Affected file: {}", file.path));
            }
            continue;
        }
        write_new_atomic(&path, &bytes)
            .map_err(|e| format!("Could not restore {}. {OCCUPIED} {e}", file.path))?;
        #[cfg(test)]
        recovery_tests::boundary();
    }
    Ok(())
}

/// Keep the original bytes so recovery never overwrites a subsequently edited session.
fn control(path: &str, before: Option<String>, after: &impl Serialize) -> Result<Control, String> {
    Ok(Control {
        path: path.into(),
        before,
        after: serde_json::to_string_pretty(after).map_err(|e| e.to_string())?,
    })
}

/// Commit the recovery instructions before changing any live source or workspace file.
fn start(root: &Path, pending: &Pending) -> Result<(), String> {
    ensure_settled(root)?;
    for change in &pending.changes {
        if read_optional(&local(root, &change.path)?)? != change.before {
            return Err("Project changed. Refresh and retry.".into());
        }
    }
    write_new_atomic(
        &local(root, PENDING)?,
        &serde_json::to_vec(pending).map_err(|e| e.to_string())?,
    )
}

/// Compare both recorded sides before each replacement. Unexpected external edits
/// require rescue rather than guessing which workspace the author intended to keep.
fn publish_controls(root: &Path, pending: &Pending, forward: bool) -> Result<(), String> {
    for change in &pending.changes {
        if !matches!(change.path.as_str(), MANIFEST | SESSION | WORLD_IDS | LEDGER) {
            return Err(CORRUPT.into());
        }
        let path = local(root, &change.path)?;
        let now = read_optional(&path)?;
        let old = change.before.as_deref();
        let new = Some(change.after.as_str());
        let target = if forward { new } else { old };
        if now.as_deref() == target {
            continue;
        }
        if now.as_deref() != old && now.as_deref() != new {
            return Err(
                "Workspace changed during recovery. Preserve both versions before retrying.".into(),
            );
        }
        if let Some(text) = target {
            if now.is_none() {
                write_new_atomic(&path, text.as_bytes())?;
            } else {
                write_atomic(&path, text.as_bytes())?;
            }
        } else {
            fs::remove_file(path).map_err(|e| e.to_string())?;
        }
        #[cfg(test)]
        recovery_tests::boundary();
    }
    fs::remove_file(local(root, PENDING)?).map_err(|e| e.to_string())
}

/// Replay only after a complete saved copy exists. Recovery never removes a live source.
pub fn recover_pending_locked(root: &Path) -> Result<(), String> {
    if !root.join(PENDING).try_exists().map_err(|e| e.to_string())? {
        return Ok(());
    }
    let raw = read_optional(&local(root, PENDING)?)?.ok_or(CORRUPT)?;
    let pending: Pending = serde_json::from_str(&raw).map_err(|_| CORRUPT)?;
    let saved = verified(root, &pending.item)?;
    put_sources(root, &pending.item, &saved, true)?;
    publish_controls(root, &pending, pending.restoring)
}

/// Read project identity reservations and restoration status from one consistent snapshot.
fn read_index(root: &Path) -> Result<(Option<String>, Vec<DeletedItem>), String> {
    let text = read_optional(&local(root, LEDGER)?)?;
    let rows = serde_json::from_str(text.as_deref().unwrap_or("[]")).map_err(|_| CORRUPT)?;
    Ok((text, rows))
}

/// List the recoverable owners only. Missing or damaged payloads remain visible
/// so a failed verification can be explained without discarding author history.
pub fn list(root: &Path) -> Result<Vec<DeletedItem>, String> {
    let project = read_manifest(root)?;
    let _lock = SaveTransaction::begin(root)?;
    Ok(index(root)?
        .into_iter()
        .rev()
        .filter(|i| !i.restored && i.project_id == project.id)
        .collect())
}

/// Reclaim one original identity only after verifying all locations are still free.
/// Do not restore the old tab session over tabs edited since deletion.
pub fn restore(root: &Path, id: &str) -> Result<ProjectWorkspace, String> {
    read_manifest(root)?;
    let _lock = SaveTransaction::begin(root)?;
    let (before, mut rows) = read_index(root)?;
    let item = rows
        .iter_mut()
        .find(|row| row.id == id && !row.restored)
        .ok_or("Deleted item is unavailable. Refresh the list.")?;
    let snapshot = verified(root, item)?;
    if let Some(story) = &item.story_id {
        let raw = fs::read(local(root, &format!("stories/{story}/story.json"))?)
            .map_err(|_| "Restore the owning story first.")?;
        let owner: serde_json::Value = serde_json::from_slice(&raw).map_err(|_| CORRUPT)?;
        if owner["id"] != *story || owner["project_id"] != item.project_id {
            return Err(CORRUPT.into());
        }
    }
    for relative in locations(item)? {
        if local(root, &relative)?.try_exists().map_err(|e| e.to_string())? {
            return Err(format!("{OCCUPIED} Affected location: {relative}"));
        }
    }
    let original = item.clone();
    item.restored = true;
    let pending =
        Pending { restoring: true, item: original, changes: vec![control(LEDGER, before, &rows)?] };
    start(root, &pending)?;
    #[cfg(test)]
    recovery_tests::boundary();
    put_sources(root, &pending.item, &snapshot, false)
        .and_then(|_| publish_controls(root, &pending, true))
        .map_err(|e| {
            format!(
                "Restore interrupted. Original copy retained in trash/{}. Reopen to retry. {e}",
                pending.item.id
            )
        })?;
    read_workspace(root)
}

/// Enumerate only verified archive payloads referenced by the retirement ledger.
/// A restored row keeps its original immutable archive and still reserves its ID.
pub(crate) fn backup_files(root: &Path) -> Result<BTreeSet<String>, String> {
    ensure_settled(root)?;
    let mut files = BTreeSet::new();
    for mut item in index(root)? {
        item.restored = false;
        let snapshot = verified(root, &item)?;
        files.insert(format!("trash/{}/item.json", item.id));
        for i in 0..snapshot.files.len() {
            files.insert(format!("trash/{}/{i}.bin", item.id));
        }
    }
    Ok(files)
}

#[cfg(test)]
#[path = "trash_recovery_tests.rs"]
mod recovery_tests;
