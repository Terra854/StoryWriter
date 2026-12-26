// Implements revision tracking for Revision history. Revision records preserve preview,
// restore, and attribution data around user-approved changes.
use std::fs;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::models::revision::{
    ListRevisionsRequest, ListRevisionsResponse, PreviewRevisionRequest, PreviewRevisionResponse,
    RestoreRevisionRequest, RestoreRevisionResponse, Revision,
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

/// Add the immutable previous snapshot and manifest row to the same transaction as the edit.
pub fn stage_revision(
    tx: &mut SaveTransaction<'_>,
    root: &Path,
    target: RevisionTarget,
    source: &str,
    summary: &str,
    content: &str,
) -> Result<Revision, String> {
    let id = format!("rev_{}", Uuid::new_v4().simple());
    let snapshot_path = format!(
        "revisions/patches/{}_{}_{}.md",
        safe_segment(&target.target_type),
        safe_segment(&target.target_id),
        id,
    );
    tx.stage(&root.join(&snapshot_path), None, content.to_string())?;

    let revision = Revision {
        id,
        target_type: target.target_type,
        target_id: target.target_id,
        story_id: target.story_id,
        document_id: target.document_id,
        entry_id: target.entry_id,
        title: target.title,
        source: normalize_source(source),
        summary: summary.trim().to_string(),
        patch_path: None,
        snapshot_path,
        word_count: word_count(content),
        created_at: project_lifecycle::now_rfc3339(),
    };
    let path = manifest_path(root);
    let previous = read_optional(&path)?;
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
    let mut revisions = read_revisions(root)?
        .into_iter()
        .filter(|revision| {
            revision.target_type == request.target_type && revision.target_id == target_id
        })
        .collect::<Vec<_>>();
    revisions.reverse();
    Ok(ListRevisionsResponse { revisions })
}

/// Implements the preview revision operation for Revision history.
pub fn preview_revision(
    request: PreviewRevisionRequest,
) -> Result<PreviewRevisionResponse, String> {
    let root = Path::new(&request.project_path);
    let revision = find_revision(root, &request.revision_id)?;
    let content = read_revision_snapshot(root, &revision)?;
    Ok(PreviewRevisionResponse { revision, content })
}

/// Implements the restore revision operation for Revision history.
pub fn restore_revision(
    request: RestoreRevisionRequest,
) -> Result<RestoreRevisionResponse, String> {
    let root_path = PathBuf::from(&request.project_path);
    let root = root_path.as_path();
    let revision = find_revision(root, &request.revision_id)?;
    let content = read_revision_snapshot(root, &revision)?;

    match revision.target_type.as_str() {
        "manuscript" => restore_manuscript_revision(root, revision, content, request),
        "world_entry" => restore_world_entry_revision(root, revision, content, request),
        _ => Err("Revision target type is not supported for restore.".to_string()),
    }
}

/// Implements the restore manuscript revision operation for Revision history.
fn restore_manuscript_revision(
    root: &Path,
    revision: Revision,
    content: String,
    request: RestoreRevisionRequest,
) -> Result<RestoreRevisionResponse, String> {
    let story_id =
        revision.story_id.clone().ok_or_else(|| "Revision is missing story id.".to_string())?;
    let document_id = revision
        .document_id
        .clone()
        .ok_or_else(|| "Revision is missing document id.".to_string())?;
    let current = project_lifecycle::read_document(root, &story_id, &document_id)?;
    ensure_expected_current_matches(&request.expected_current_content, &current.content)?;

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
    ensure_expected_current_matches(&request.expected_current_content, current.notes.trim_end())?;

    let (restored_world_entry, created_revision) =
        edit_world_entries::restore_world_entry_notes_checked(
            root,
            &entry_id,
            &content,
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
        if expected.trim_end() != saved_content.trim_end() {
            return Err(
                "Current document has unsaved changes. Save or discard them before restoring a revision."
                    .to_string(),
            );
        }
    }
    Ok(())
}

/// Implements the read revisions operation for Revision history.
fn read_revisions(root: &Path) -> Result<Vec<Revision>, String> {
    let path = manifest_path(root);
    if !path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(path).map_err(|error| error.to_string())?;
    let mut revisions = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let revision = serde_json::from_str::<Revision>(trimmed)
            .map_err(|error| format!("Invalid revision manifest line {}: {error}", index + 1))?;
        revisions.push(revision);
    }
    Ok(revisions)
}

/// Implements the find revision operation for Revision history.
fn find_revision(root: &Path, revision_id: &str) -> Result<Revision, String> {
    read_revisions(root)?
        .into_iter()
        .find(|revision| revision.id == revision_id)
        .ok_or_else(|| "Revision was not found.".to_string())
}

/// Implements the read revision snapshot operation for Revision history.
fn read_revision_snapshot(root: &Path, revision: &Revision) -> Result<String, String> {
    fs::read_to_string(root.join(&revision.snapshot_path)).map_err(|error| error.to_string())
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
        "manual" | "ai_assisted" | "restored" | "imported" | "system" => source.trim().to_string(),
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

/// Implements the word count operation for Revision history.
fn word_count(content: &str) -> usize {
    content
        .split(|character: char| {
            !character.is_alphanumeric() && character != '\'' && character != '’'
        })
        .filter(|token| token.chars().any(char::is_alphanumeric))
        .count()
}
