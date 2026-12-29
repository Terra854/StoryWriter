// Implements manuscript and document-store behavior for Chapter organization. Service
// functions own validation and workspace updates behind thin Tauri commands.
use std::collections::HashSet;
use std::fs;
use std::path::Path;

use super::structural;
use crate::models::document_store_chapter_organization::{
    ChapterGuard, ChapterVersion, CheckedChange,
};
use crate::models::document_store_chapter_organization::{
    RenameChapterRequest, RenameChapterResponse, ReorderChaptersRequest, ReorderChaptersResponse,
};
use crate::models::manuscript_document::ManuscriptDocument;
use crate::services::project_store::atomic_write::{check_version, disk_version, SaveTransaction};
use crate::services::project_store::path_safety::join_project_path;
use crate::services::project_store::project_lifecycle::manuscript_metadata_path;
use crate::services::project_store::project_lifecycle::{
    now_rfc3339, read_document, read_workspace,
};

/// Implements the rename chapter operation for Chapter organization.
pub fn rename_chapter(request: RenameChapterRequest) -> Result<RenameChapterResponse, String> {
    Ok(rename_impl(request, None, None)?.result)
}

/// Renderer calls always include the baseline of the specific chapter under review.
pub fn rename_checked(
    request: RenameChapterRequest,
    guards: Vec<ChapterGuard>,
) -> Result<CheckedChange<RenameChapterResponse>, String> {
    rename_impl(request, Some(guards), None)
}

/// Desktop edits require the same physical folder and manifest that supplied the open tree.
pub fn rename_bound(
    request: RenameChapterRequest,
    guards: Vec<ChapterGuard>,
    project_id: &str,
    resolved_root: &Path,
) -> Result<CheckedChange<RenameChapterResponse>, String> {
    rename_impl(request, Some(guards), Some((project_id, resolved_root)))
}

/// Read the owner, verify the reviewed version and publish under one project lock.
fn rename_impl(
    request: RenameChapterRequest,
    guards: Option<Vec<ChapterGuard>>,
    owner: Option<(&str, &Path)>,
) -> Result<CheckedChange<RenameChapterResponse>, String> {
    let root = Path::new(&request.project_path);
    let mut tx = match owner {
        Some((id, resolved)) => SaveTransaction::begin_review(root, id, resolved)?,
        None => SaveTransaction::begin(root)?,
    };
    let (mut manifest, raw_manifest) = structural::manifest(root)?;
    let workspace_before = read_workspace(root)?;
    let story_id = request.story_id.trim();
    let document_id = request.document_id.trim();
    let title = request.title.trim();
    if story_id.is_empty() || document_id.is_empty() {
        return Err("Story and document ids are required before renaming a chapter.".to_string());
    }
    if title.is_empty() {
        return Err("Chapter title is required.".to_string());
    }

    let existing_document = workspace_before
        .documents
        .iter()
        .find(|candidate| candidate.story_id == story_id && candidate.id == document_id)
        .ok_or_else(|| "Document was not found.".to_string())?;

    verify_count(&guards, 1)?;
    let (document, version) = stage_chapter(
        root,
        &mut tx,
        existing_document,
        &guards,
        serde_json::json!({"title":title,"updated_at":now_rfc3339()}),
    )?;
    manifest.updated_at = now_rfc3339();
    structural::stage_manifest(&mut tx, root, raw_manifest, &manifest)?;
    tx.commit()?;

    let active_document = if manifest.active_story_id.as_deref() == Some(story_id)
        && manifest.active_document_id.as_deref() == Some(document_id)
    {
        Some(read_document(root, story_id, document_id)?)
    } else {
        None
    };

    Ok(CheckedChange {
        result: RenameChapterResponse {
            document,
            workspace: read_workspace(root)?,
            active_document,
        },
        versions: vec![version],
    })
}

/// Implements the reorder chapters operation for Chapter organization.
pub fn reorder_chapters(
    request: ReorderChaptersRequest,
) -> Result<ReorderChaptersResponse, String> {
    Ok(reorder_impl(request, None, None)?.result)
}

/// Require a complete set of owner-qualified versions before changing any row.
pub fn reorder_checked(
    request: ReorderChaptersRequest,
    guards: Vec<ChapterGuard>,
) -> Result<CheckedChange<ReorderChaptersResponse>, String> {
    reorder_impl(request, Some(guards), None)
}

/// Desktop edits require the same physical folder and manifest that supplied the open tree.
pub fn reorder_bound(
    request: ReorderChaptersRequest,
    guards: Vec<ChapterGuard>,
    project_id: &str,
    resolved_root: &Path,
) -> Result<CheckedChange<ReorderChaptersResponse>, String> {
    reorder_impl(request, Some(guards), Some((project_id, resolved_root)))
}

/// The entire permutation is staged before the first metadata file becomes visible.
fn reorder_impl(
    request: ReorderChaptersRequest,
    guards: Option<Vec<ChapterGuard>>,
    owner: Option<(&str, &Path)>,
) -> Result<CheckedChange<ReorderChaptersResponse>, String> {
    let root = Path::new(&request.project_path);
    let mut tx = match owner {
        Some((id, resolved)) => SaveTransaction::begin_review(root, id, resolved)?,
        None => SaveTransaction::begin(root)?,
    };
    let (mut manifest, raw_manifest) = structural::manifest(root)?;
    let workspace_before = read_workspace(root)?;
    let story_id = request.story_id.trim();
    if story_id.is_empty() {
        return Err("Story id is required before reordering chapters.".to_string());
    }
    if !workspace_before.stories.iter().any(|story| story.id == story_id) {
        return Err("Story was not found.".to_string());
    }

    let mut story_documents: Vec<ManuscriptDocument> = workspace_before
        .documents
        .iter()
        .filter(|document| document.story_id == story_id)
        .cloned()
        .collect();
    story_documents.sort_by_key(|document| document.display_order);

    let existing_ids: HashSet<&str> =
        story_documents.iter().map(|document| document.id.as_str()).collect();
    let mut seen = HashSet::new();
    for document_id in &request.ordered_document_ids {
        let trimmed = document_id.trim();
        if trimmed.is_empty() {
            return Err("Chapter order cannot include an empty document id.".to_string());
        }
        if !existing_ids.contains(trimmed) {
            return Err("Chapter order includes a document that is not in this story.".to_string());
        }
        if !seen.insert(trimmed.to_string()) {
            return Err("Chapter order cannot include duplicate documents.".to_string());
        }
    }

    if request.ordered_document_ids.len() != story_documents.len() {
        return Err("Chapter order must include every document in the story.".to_string());
    }

    verify_count(&guards, story_documents.len())?;
    let mut reordered = Vec::with_capacity(story_documents.len());
    let mut versions = Vec::with_capacity(story_documents.len());
    let now = now_rfc3339();
    for (index, document_id) in request.ordered_document_ids.iter().enumerate() {
        let document = story_documents
            .iter()
            .find(|candidate| candidate.id == document_id.trim())
            .ok_or("Document was not found.")?;
        let (updated, version) = stage_chapter(
            root,
            &mut tx,
            document,
            &guards,
            serde_json::json!({"display_order":index+1,"updated_at":now}),
        )?;
        versions.push(version);
        reordered.push(updated);
    }
    manifest.updated_at = now;
    structural::stage_manifest(&mut tx, root, raw_manifest, &manifest)?;
    tx.commit()?;
    Ok(CheckedChange {
        result: ReorderChaptersResponse { documents: reordered, workspace: read_workspace(root)? },
        versions,
    })
}

/// Reject supersets as well as missing guards. The loop below verifies exact ownership.
fn verify_count(guards: &Option<Vec<ChapterGuard>>, count: usize) -> Result<(), String> {
    if guards.as_ref().is_some_and(|g| g.len() != count) {
        return Err("save_conflict: Refresh the chapter list first.".into());
    }
    Ok(())
}

/// Keep raw JSON extensions and body bytes. A no-op body stage makes external prose
/// changes conflict at publication instead of adopting unseen prose into an open tab.
fn stage_chapter(
    root: &Path,
    tx: &mut SaveTransaction<'_>,
    existing: &ManuscriptDocument,
    guards: &Option<Vec<ChapterGuard>>,
    patch: serde_json::Value,
) -> Result<(ManuscriptDocument, ChapterVersion), String> {
    let story = &existing.story_id;
    let id = &existing.id;
    let path = manuscript_metadata_path(root, story, id)?;
    let body = path.with_extension("md");
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let metadata: ManuscriptDocument = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    if metadata.id != *id
        || metadata.story_id != *story
        || join_project_path(root, &metadata.content_path)? != body
        || join_project_path(root, &metadata.metadata_path)? != path
    {
        return Err("Document identity mismatch.".into());
    }
    let content = fs::read_to_string(&body).map_err(|e| e.to_string())?;
    let previous = disk_version(&[Some(&raw), Some(&content)]);
    if let Some(guards) = guards {
        let guard = guards
            .iter()
            .find(|g| g.story_id == *story && g.document_id == *id)
            .ok_or("save_conflict: Missing reviewed chapter version.")?;
        check_version(Some(&guard.disk_version), &previous)?;
        if guard.reviewed.as_ref().is_some_and(|reviewed| reviewed != existing) {
            return Err("save_conflict: Chapter metadata changed. Refresh before editing.".into());
        }
    }
    let after = structural::merged(&raw, patch)?;
    let updated = serde_json::from_str(&after).map_err(|e| e.to_string())?;
    let version = ChapterVersion {
        story_id: story.clone(),
        document_id: id.clone(),
        previous,
        disk_version: disk_version(&[Some(&after), Some(&content)]),
    };
    tx.stage(&body, Some(content.clone()), content)?;
    tx.stage(&path, Some(raw), after)?;
    Ok((updated, version))
}
