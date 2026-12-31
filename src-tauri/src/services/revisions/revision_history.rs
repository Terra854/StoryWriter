// Implements revision tracking for Revision history. Revision records preserve preview,
// restore, and attribution data around user-approved changes.
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::models::revision::{
    ListRevisionsRequest, ListRevisionsResponse, PreviewRevisionRequest, PreviewRevisionResponse,
    RestoreRevisionRequest, RestoreRevisionResponse, Revision, RevisionOwner,
    WorldRevisionSnapshot,
};
use crate::services::project_store::atomic_write::{read_optional, SaveTransaction};
use crate::services::project_store::project_lifecycle;
use crate::services::world_store::edit_world_entries;

/// Carries Revision Target data across the Revision history backend boundary.
#[derive(Debug, Clone)]
pub struct RevisionTarget {
    pub target_type: String,
    pub target_id: String,
    pub story_id: Option<String>,
    pub document_id: Option<String>,
    pub entry_id: Option<String>,
    pub title: String,
}

/// Implements the manuscript target operation for Revision history.
pub fn manuscript_target(story_id: &str, document_id: &str, title: &str) -> RevisionTarget {
    RevisionTarget {
        target_type: "manuscript".to_string(),
        target_id: format!("{story_id}/{document_id}"),
        story_id: Some(story_id.to_string()),
        document_id: Some(document_id.to_string()),
        entry_id: None,
        title: title.to_string(),
    }
}

/// Implements the world entry target operation for Revision history.
pub fn world_entry_target(entry_id: &str, title: &str) -> RevisionTarget {
    RevisionTarget {
        target_type: "world_entry".to_string(),
        target_id: entry_id.to_string(),
        story_id: None,
        document_id: None,
        entry_id: Some(entry_id.to_string()),
        title: title.to_string(),
    }
}

/// Implements the record revision operation for Revision history.
pub fn record_revision(
    root: impl AsRef<Path>,
    target: RevisionTarget,
    source: &str,
    summary: &str,
    content: &str,
) -> Result<Revision, String> {
    let root = root.as_ref();
    let mut tx = SaveTransaction::begin(root)?;
    let revision = stage_revision(&mut tx, root, target, source, summary, content)?;
    tx.commit()?;
    Ok(revision)
}

/// Only ordinary automatic saves share a milestone. The caller already holds the project lock.
/// Persisted timestamps let a restart retain the same per-document interval.
pub(crate) fn milestone_due(
    root: &Path,
    target: &RevisionTarget,
    source: &str,
) -> Result<bool, String> {
    if source != "autosave" {
        return Ok(true);
    }
    let now = now_millis();
    let rows = read_revisions(root)?;
    let previous = rows.iter().rev().find(|r| {
        r.source == "autosave"
            && r.target_type == target.target_type
            && r.target_id == target.target_id
    });
    let Some(revision) = previous else { return Ok(true) };
    let Some(when) = revision.created_at_ms else { return Ok(true) };
    if !(0..60000).contains(&now.saturating_sub(when)) {
        return Ok(true);
    }
    // Missing or damaged history must never suppress a fresh recoverable milestone.
    Ok(read_revision_snapshot(root, revision)
        .and_then(|text| read_companion(root, revision, &text))
        .is_err())
}

/// Use integer milliseconds because the display timestamp is rounded to seconds.
fn now_millis() -> i64 {
    (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as i64
}

/// Add the immutable previous snapshot and manifest row to the same transaction as the edit.
pub fn stage_revision(
    tx: &mut SaveTransaction<'_>,
    root: &Path,
    target: RevisionTarget,
    source: &str,
    summary: &str,
    content: &str,
) -> Result<Revision, String> {
    stage_snapshot(tx, root, target, source, summary, content, None)
}

/// Publish the previous files with the same transaction as the world change.
pub(crate) fn stage_world_revision(
    tx: &mut SaveTransaction<'_>,
    root: &Path,
    target: RevisionTarget,
    source: &str,
    summary: &str,
    notes: &str,
    snapshot: WorldRevisionSnapshot,
) -> Result<Revision, String> {
    stage_snapshot(tx, root, target, source, summary, notes, Some(snapshot))
}

/// The original Markdown stays directly readable. The optional companion is bound to its bytes.
fn stage_snapshot(
    tx: &mut SaveTransaction<'_>,
    root: &Path,
    target: RevisionTarget,
    source: &str,
    summary: &str,
    content: &str,
    world: Option<WorldRevisionSnapshot>,
) -> Result<Revision, String> {
    let id = format!("rev_checked_{}", Uuid::new_v4().simple());
    let snapshot_path = format!(
        "revisions/patches/{}_{}_{}.md",
        safe_segment(&target.target_type),
        safe_segment(&target.target_id),
        id,
    );
    tx.stage(&root.join(&snapshot_path), None, content.to_string())?;

    let patch_path = if let Some(snapshot) = world {
        let raw = serde_json::to_string(&snapshot).map_err(|e| e.to_string())?;
        let path = companion_path(&id, content, &raw);
        tx.stage(&root.join(&path), None, raw)?;
        Some(path)
    } else {
        None
    };
    let mut revision = Revision {
        integrity: None,
        created_at_ms: Some(now_millis()),
        id,
        target_type: target.target_type,
        target_id: target.target_id,
        story_id: target.story_id,
        document_id: target.document_id,
        entry_id: target.entry_id,
        title: target.title,
        source: normalize_source(source),
        summary: summary.trim().to_string(),
        patch_path,
        snapshot_path,
        word_count: word_count(content),
        created_at: project_lifecycle::now_rfc3339(),
    };
    revision.integrity = Some(snapshot_integrity(&revision, content)?);
    let path = manifest_path(root);
    let previous = read_optional(&path).map_err(|_| {
        "Cannot read revision history. Inspect Revisions and repair unreadable rows before saving."
    })?;
    let mut next = previous.clone().unwrap_or_default();
    if !next.is_empty() && !next.ends_with('\n') {
        next.push('\n');
    }
    next.push_str(&serde_json::to_string(&revision).map_err(|e| e.to_string())?);
    next.push('\n');
    tx.stage(&path, previous, next)?;
    Ok(revision)
}

/// Implements the list revisions operation for Revision history.
pub fn list_revisions(request: ListRevisionsRequest) -> Result<ListRevisionsResponse, String> {
    let root = Path::new(&request.project_path);
    let target_id = target_id_from_request(&request)?;
    let history = read_history(root)?;
    let mut revisions = history
        .revisions
        .into_iter()
        .filter(|revision| {
            revision.target_type == request.target_type && revision.target_id == target_id
        })
        .collect::<Vec<_>>();
    revisions.reverse();
    Ok(ListRevisionsResponse {
        revisions,
        damaged_lines: history.damaged_lines,
        manifest_version: history.version,
    })
}

/// Implements the preview revision operation for Revision history.
pub fn preview_revision(
    request: PreviewRevisionRequest,
) -> Result<PreviewRevisionResponse, String> {
    let root = Path::new(&request.project_path);
    let revision = find_revision(root, &request.revision_id)?;
    let content = read_revision_snapshot(root, &revision)?;
    let world_snapshot = read_companion(root, &revision, &content)?;
    let project = crate::services::project_store::manifest_repository::read_manifest(root)?;
    let resolved = root.canonicalize().map_err(|e| e.to_string())?;
    // Include the serialized row and the distinction between no companion, no facts file
    // and an empty file. Legacy snapshots have no intrinsic integrity value.
    let row = serde_json::to_string(&revision).map_err(|e| e.to_string())?;
    let preview_token = crate::services::project_store::atomic_write::disk_version(&[
        Some(&project.id),
        Some(&resolved.to_string_lossy()),
        Some(&row),
        Some(&content),
        world_snapshot.as_ref().map(|s| s.metadata.as_str()),
        world_snapshot.as_ref().and_then(|s| s.raw_facts.as_deref()),
    ]);
    Ok(PreviewRevisionResponse { revision, content, world_snapshot, preview_token })
}

/// The renderer restores chapters in the editor. Only a reviewed world entry can be written
/// directly here. Hold the same owner-checked lock from rereading history through publication.
pub fn restore_reviewed_world(
    request: RestoreRevisionRequest,
    expected: &str,
    token: &str,
    owner: &RevisionOwner,
) -> Result<RestoreRevisionResponse, String> {
    let root = Path::new(&request.project_path);
    let tx =
        SaveTransaction::begin_review(root, &owner.project_id, Path::new(&owner.resolved_root))?;
    let preview = preview_revision(PreviewRevisionRequest {
        project_path: request.project_path.clone(),
        revision_id: request.revision_id,
    })?;
    if preview.preview_token != token || preview.revision.target_type != "world_entry" {
        return Err(
            "History changed or requires inline review. Preview this revision again.".into()
        );
    }
    let entry = preview.revision.entry_id.as_deref().ok_or("Missing world entry.")?;
    let expected_notes =
        request.expected_current_content.as_deref().ok_or("Review the current notes first.")?;
    let (saved, created_revision) = edit_world_entries::restore_world_locked(
        tx,
        root,
        entry,
        &preview.content,
        preview.world_snapshot,
        Some(expected),
        Some(expected_notes),
        &format!("Before restoring {}", preview.revision.id),
    )?;
    Ok(RestoreRevisionResponse {
        revision: preview.revision,
        created_revision,
        restored_document: None,
        restored_world_entry: Some(saved),
    })
}

/// Implements the restore revision operation for Revision history.
pub fn restore_revision(
    request: RestoreRevisionRequest,
) -> Result<RestoreRevisionResponse, String> {
    restore_revision_checked(request, None)
}

/// Validate both reviewed content and metadata, which may have changed without altering prose.
pub fn restore_revision_checked(
    request: RestoreRevisionRequest,
    expected: Option<&str>,
) -> Result<RestoreRevisionResponse, String> {
    let root_path = PathBuf::from(&request.project_path);
    let root = root_path.as_path();
    let revision = find_revision(root, &request.revision_id)?;
    let content = read_revision_snapshot(root, &revision)?;

    match revision.target_type.as_str() {
        "manuscript" => restore_manuscript_revision(root, revision, content, request, expected),
        "world_entry" => restore_world_entry_revision(root, revision, content, request, expected),
        _ => Err("Revision target type is not supported for restore.".to_string()),
    }
}

/// Implements the restore manuscript revision operation for Revision history.
fn restore_manuscript_revision(
    root: &Path,
    revision: Revision,
    content: String,
    request: RestoreRevisionRequest,
    expected: Option<&str>,
) -> Result<RestoreRevisionResponse, String> {
    let story_id =
        revision.story_id.clone().ok_or_else(|| "Revision is missing story id.".to_string())?;
    let document_id = revision
        .document_id
        .clone()
        .ok_or_else(|| "Revision is missing document id.".to_string())?;
    let current = project_lifecycle::read_document(root, &story_id, &document_id)?;
    ensure_expected_current_matches(&request.expected_current_content, &current.content)?;
    crate::services::project_store::atomic_write::check_version(
        expected,
        current.disk_version.as_deref().ok_or("Missing manuscript disk version.")?,
    )?;

    let (restored_document, created_revision) = project_lifecycle::save_document_internal(
        root,
        &story_id,
        &document_id,
        &content,
        Some(&current.title),
        Some(("restored", &format!("Before restoring {}", revision.id))),
        current.disk_version.as_deref(),
    )?;

    Ok(RestoreRevisionResponse {
        revision,
        created_revision,
        restored_document: Some(restored_document),
        restored_world_entry: None,
    })
}

/// Implements the restore world entry revision operation for Revision history.
fn restore_world_entry_revision(
    root: &Path,
    revision: Revision,
    content: String,
    request: RestoreRevisionRequest,
    expected: Option<&str>,
) -> Result<RestoreRevisionResponse, String> {
    let entry_id = revision
        .entry_id
        .clone()
        .ok_or_else(|| "Revision is missing world entry id.".to_string())?;
    let current = edit_world_entries::read_world_entry(
        crate::models::world_store_edit_world_entries::ReadWorldEntryRequest {
            project_path: root.to_string_lossy().to_string(),
            entry_id: entry_id.clone(),
        },
    )?;
    ensure_expected_current_matches(&request.expected_current_content, &current.notes)?;

    crate::services::project_store::atomic_write::check_version(expected, &current.disk_version)?;
    let companion = read_companion(root, &revision, &content)?;
    let (restored_world_entry, created_revision) = edit_world_entries::restore_world_entry_checked(
        root,
        &entry_id,
        &content,
        companion,
        Some(&current.disk_version),
        &format!("Before restoring {}", revision.id),
    )?;

    Ok(RestoreRevisionResponse {
        revision,
        created_revision,
        restored_document: None,
        restored_world_entry: Some(restored_world_entry),
    })
}

/// Implements the ensure expected current matches operation for Revision history.
fn ensure_expected_current_matches(
    expected_current_content: &Option<String>,
    saved_content: &str,
) -> Result<(), String> {
    if let Some(expected) = expected_current_content {
        if expected != saved_content {
            return Err(
                "Current document has unsaved changes. Save or discard them before restoring a revision."
                    .to_string(),
            );
        }
    }
    Ok(())
}

/// Read-only rescue deliberately bypasses journal replay. The verified copy relocates the
/// pending record beneath .rescue so reopening it cannot silently choose a side.
pub fn rescue_pending_save(root: &Path, destination_parent: &Path) -> Result<String, String> {
    let journal = root.join("revisions/.pending-editor-save");
    if !journal.try_exists().map_err(|_| "Cannot inspect pending save.")? || journal.is_symlink() {
        return Err("No pending save is available. Try opening the project again.".into());
    }
    let destination =
        destination_parent.join(format!("StoryWriter rescue {}", Uuid::new_v4().simple()));
    crate::services::project_store::backup::rescue_copy(root, &destination)?;
    Ok(destination.to_string_lossy().into_owned())
}

/// Keep a byte-preserving copy of both damaged and valid rows, including unknown JSON properties.
struct History {
    revisions: Vec<Revision>,
    damaged_lines: Vec<usize>,
    version: String,
    original: Vec<u8>,
    repaired: Vec<u8>,
}

/// Only an unambiguous owner can authorize a restore. A repeated ID taints every occurrence.
fn valid_owner(row: &Revision) -> bool {
    if row.id.trim().is_empty() {
        return false;
    }
    let valid =
        |s: &str| !s.trim().is_empty() && !s.contains(['/', '\\', ':']) && s != "." && s != "..";
    match row.target_type.as_str() {
        "manuscript" => {
            row.story_id.as_deref().zip(row.document_id.as_deref()).is_some_and(|(story, doc)| {
                valid(story) && valid(doc) && row.target_id == format!("{story}/{doc}")
            })
        }
        "world_entry" => {
            row.entry_id.as_deref().is_some_and(|entry| valid(entry) && entry == row.target_id)
        }
        _ => false,
    }
}

/// Scan independently, including a truncated UTF-8 tail, so one bad row never hides another target.
fn read_history(root: &Path) -> Result<History, String> {
    let path = manifest_path(root);
    if path.is_symlink() {
        return Err("The revision manifest must stay inside the project.".into());
    }
    let original = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(format!("Cannot read revision history: {error}")),
    };
    Ok(parse_history(original))
}

/// Share the same duplicate-ID and damaged-line rules with read-only activity summaries.
/// The caller bounds the supplied snapshot before handing it to the manifest parser.
pub(crate) fn activity_rows(original: Vec<u8>) -> (Vec<Revision>, usize) {
    let history = parse_history(original);
    (history.revisions, history.damaged_lines.len())
}

/// Preserve original row bytes for the separate, explicitly reviewed repair operation.
fn parse_history(original: Vec<u8>) -> History {
    let mut counts = HashMap::new();
    let mut lines = Vec::new();
    for (offset, line) in original.split_inclusive(|b| *b == b'\n').enumerate() {
        let row = serde_json::from_slice::<Revision>(line).ok().filter(valid_owner);
        if let Some(row) = &row {
            *counts.entry(row.id.clone()).or_insert(0usize) += 1
        }
        lines.push((offset + 1, line, row));
    }
    let mut revisions = vec![];
    let mut repaired = Vec::with_capacity(original.len());
    let mut damaged_lines = vec![];
    for (number, line, row) in lines {
        if let Some(row) = row.filter(|r| counts.get(&r.id) == Some(&1)) {
            repaired.extend_from_slice(line);
            revisions.push(row)
        } else if line.iter().all(u8::is_ascii_whitespace) {
            repaired.extend_from_slice(line)
        } else {
            damaged_lines.push(number)
        }
    }
    let version = format!("{:x}", Sha256::digest(&original));
    History { revisions, damaged_lines, version, original, repaired }
}

/// Keep an immutable copy before publication. Non-UTF-8 originals cannot be put in the text
/// journal, so preserve those with an exclusive, synced binary copy before atomic replacement.
pub fn repair_revision_history(root: &Path, expected: &str) -> Result<String, String> {
    repair_locked(SaveTransaction::begin(root)?, root, expected)
}

/// A replacement project cannot inherit the previous workspace's repair permission.
pub fn repair_reviewed_history(
    root: &Path,
    expected: &str,
    owner: &RevisionOwner,
) -> Result<String, String> {
    let tx =
        SaveTransaction::begin_review(root, &owner.project_id, Path::new(&owner.resolved_root))?;
    repair_locked(tx, root, expected)
}

/// Keep the same lock while checking the reviewed index and archiving its original bytes.
fn repair_locked(
    mut tx: SaveTransaction<'_>,
    root: &Path,
    expected: &str,
) -> Result<String, String> {
    let history = read_history(root)?;
    crate::services::project_store::atomic_write::check_version(Some(expected), &history.version)?;
    if history.damaged_lines.is_empty() {
        return Err("No unreadable history rows need repair.".into());
    }
    let dir = root.join("revisions/repair");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    if fs::canonicalize(&dir).map_err(|e| e.to_string())?
        != fs::canonicalize(root).map_err(|e| e.to_string())?.join("revisions/repair")
    {
        return Err("Invalid revision repair directory.".into());
    }
    let relative = format!("revisions/repair/manifest-{}.jsonl", Uuid::new_v4().simple());
    let archive = root.join(&relative);
    let path = manifest_path(root);
    if let Ok(original) = std::str::from_utf8(&history.original) {
        tx.stage(&archive, None, original.to_owned())?;
        tx.stage(
            &path,
            Some(original.to_owned()),
            String::from_utf8(history.repaired).map_err(|_| "Unreadable repaired history.")?,
        )?;
        tx.commit()?;
    } else {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&archive)
            .map_err(|e| e.to_string())?;
        file.write_all(&history.original)
            .and_then(|_| file.sync_all())
            .map_err(|e| e.to_string())?;
        drop(file);
        #[cfg(unix)]
        fs::File::open(&dir).and_then(|f| f.sync_all()).map_err(|e| e.to_string())?;
        if fs::read(&archive).map_err(|e| e.to_string())? != history.original
            || fs::read(&path).map_err(|e| e.to_string())? != history.original
        {
            return Err("save_conflict: Revision history changed. Refresh before repairing.".into());
        }
        crate::services::project_store::atomic_write::write_atomic(&path, &history.repaired)?;
    }
    Ok(relative)
}

/// List and restore share the same ambiguity rules.
fn read_revisions(root: &Path) -> Result<Vec<Revision>, String> {
    Ok(read_history(root)?.revisions)
}

/// Implements the find revision operation for Revision history.
fn find_revision(root: &Path, revision_id: &str) -> Result<Revision, String> {
    read_revisions(root)?
        .into_iter()
        .find(|revision| revision.id == revision_id)
        .ok_or_else(|| "Revision was not found.".to_string())
}

/// Hash a canonical representation of the known row fields and the exact Markdown bytes.
fn snapshot_integrity(revision: &Revision, content: &str) -> Result<String, String> {
    let mut row = revision.clone();
    row.integrity = None;
    let raw = serde_json::to_string(&row).map_err(|e| e.to_string())?;
    Ok(crate::services::project_store::atomic_write::disk_version(&[Some(&raw), Some(content)]))
}

/// Recheck the snapshot on every preview and restore. Never downgrade a new record to legacy.
fn read_revision_snapshot(root: &Path, revision: &Revision) -> Result<String, String> {
    let path = crate::services::project_store::path_safety::join_project_path(
        root,
        &revision.snapshot_path,
    )?;
    if path.parent() != Some(root.join("revisions/patches").as_path())
        || path.extension().is_none_or(|s| s != "md")
        || path.is_symlink()
    {
        return Err("Invalid revision snapshot location.".into());
    }
    let content =
        crate::services::search::retrieval::read_source_text(root, &revision.snapshot_path)
            .map_err(|_| "Revision snapshot missing or unreadable.")?;
    if revision.integrity.is_some() || revision.id.starts_with("rev_checked_") {
        let digest = snapshot_integrity(revision, &content)?;
        if revision.integrity.as_deref() != Some(digest.as_str()) {
            return Err(
                "Revision integrity check failed. The original snapshot was preserved.".into()
            );
        }
    }
    Ok(content)
}

/// Bind the complete state to the original text so an edited or moved companion cannot be restored.
fn companion_path(id: &str, content: &str, raw: &str) -> String {
    let digest =
        crate::services::project_store::atomic_write::disk_version(&[Some(content), Some(raw)]);
    format!("revisions/patches/{}_{}.world.json", safe_segment(id), digest)
}

/// Missing companions for new revisions are an error, never a silent downgrade to notes only.
fn read_companion(
    root: &Path,
    revision: &Revision,
    content: &str,
) -> Result<Option<WorldRevisionSnapshot>, String> {
    let Some(relative) = revision
        .patch_path
        .as_deref()
        .filter(|p| revision.target_type == "world_entry" && p.ends_with(".world.json"))
    else {
        return Ok(None);
    };
    let path = crate::services::project_store::path_safety::join_project_path(root, relative)?;
    if path.parent() != Some(root.join("revisions/patches").as_path()) || path.is_symlink() {
        return Err("Invalid world revision location.".into());
    }
    let raw = crate::services::search::retrieval::read_source_text(root, relative)
        .map_err(|_| "Missing world revision data.")?;
    if companion_path(&revision.id, content, &raw) != relative {
        return Err("World revision data changed. Refresh history before restoring.".into());
    }
    serde_json::from_str(&raw).map(Some).map_err(|_| "Damaged world revision data.".into())
}

/// Implements the target id from request operation for Revision history.
fn target_id_from_request(request: &ListRevisionsRequest) -> Result<String, String> {
    match request.target_type.as_str() {
        "manuscript" => {
            let story_id = required_id(request.story_id.as_deref(), "Story id is required.")?;
            let document_id =
                required_id(request.document_id.as_deref(), "Document id is required.")?;
            Ok(format!("{story_id}/{document_id}"))
        }
        "world_entry" => required_id(request.entry_id.as_deref(), "World entry id is required.")
            .map(str::to_string),
        _ => Err("Revision target type is not supported.".to_string()),
    }
}

/// Implements the required id operation for Revision history.
fn required_id<'a>(value: Option<&'a str>, message: &str) -> Result<&'a str, String> {
    value.map(str::trim).filter(|value| !value.is_empty()).ok_or_else(|| message.to_string())
}

/// Implements the manifest path operation for Revision history.
fn manifest_path(root: &Path) -> PathBuf {
    root.join("revisions").join("manifest.jsonl")
}

/// Implements the normalize source operation for Revision history.
fn normalize_source(source: &str) -> String {
    match source.trim() {
        "manual" | "autosave" | "ai_assisted" | "restored" | "imported" | "system" => {
            source.trim().to_string()
        }
        _ => "manual".to_string(),
    }
}

/// Implements the safe segment operation for Revision history.
fn safe_segment(value: &str) -> String {
    let mut segment = String::with_capacity(value.len());
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            segment.push(ch);
        } else {
            segment.push('-');
        }
    }
    segment.trim_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Interrupt publication before the history manifest and companion are visible. A second open
    /// must be idempotent, and a corrupt companion cannot silently downgrade to notes-only restore.
    #[test]
    fn recovery_republishes_the_complete_world_history_once() {
        let tmp = tempfile::tempdir().unwrap();
        let project = project_lifecycle::create_project(tmp.path(), "World recovery").unwrap();
        let root = Path::new(&project.path);
        let mut tx = SaveTransaction::begin(root).unwrap();
        let path = root.join("world/entries/subject.md");
        tx.stage(&path, None, "New notes".into()).unwrap();
        let snapshot = WorldRevisionSnapshot {
            metadata: r#"{"name":"Previous"}"#.into(),
            raw_facts: Some("{\"id\":\"prior\"}\n".into()),
        };
        let revision = stage_world_revision(
            &mut tx,
            root,
            world_entry_target("subject", "Previous"),
            "manual",
            "Reviewed fact",
            "Original",
            snapshot.clone(),
        )
        .unwrap();
        tx.prepare().unwrap();
        fs::write(&path, "New notes").unwrap();
        drop(tx);
        project_lifecycle::open_project(root).unwrap();
        project_lifecycle::open_project(root).unwrap();
        let request =
            PreviewRevisionRequest { project_path: project.path.clone(), revision_id: revision.id };
        let preview = preview_revision(request.clone()).unwrap();
        assert_eq!(preview.content, "Original");
        assert_eq!(preview.world_snapshot, Some(snapshot));
        assert_eq!(read_revisions(root).unwrap().len(), 1);
        fs::write(root.join(revision.patch_path.unwrap()), "{}").unwrap();
        assert!(preview_revision(request).unwrap_err().contains("changed"));
    }
}

/// Implements the word count operation for Revision history.
fn word_count(content: &str) -> usize {
    content
        .split(|character: char| {
            !character.is_alphanumeric() && character != '\'' && character != '’'
        })
        .filter(|token| token.chars().any(char::is_alphanumeric))
        .count()
}
