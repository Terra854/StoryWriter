// Implements manuscript and document-store behavior for Chapter organization. Service
// functions own validation and workspace updates behind thin Tauri commands.
use std::collections::HashSet;
use std::fs;
use std::path::Path;

use crate::models::document_store_chapter_organization::{
    RenameChapterRequest, RenameChapterResponse, ReorderChaptersRequest, ReorderChaptersResponse,
};
use crate::models::manuscript_document::ManuscriptDocument;
use crate::services::project_store::manifest_repository::{read_manifest, write_manifest};
use crate::services::project_store::path_safety::join_project_path;
use crate::services::project_store::project_lifecycle::{
    now_rfc3339, read_document, read_workspace,
};

/// Implements the rename chapter operation for Chapter organization.
pub fn rename_chapter(request: RenameChapterRequest) -> Result<RenameChapterResponse, String> {
    let root = Path::new(&request.project_path);
    let mut manifest = read_manifest(root)?;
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

    let mut document = existing_document.clone();
    document.title = title.to_string();
    document.updated_at = now_rfc3339();
    write_json_file(join_project_path(root, &document.metadata_path)?, &document)?;

    manifest.updated_at = now_rfc3339();
    write_manifest(root, &manifest)?;

    let active_document = if manifest.active_story_id.as_deref() == Some(story_id)
        && manifest.active_document_id.as_deref() == Some(document_id)
    {
        Some(read_document(root, story_id, document_id)?)
    } else {
        None
    };

    Ok(RenameChapterResponse { document, workspace: read_workspace(root)?, active_document })
}

/// Implements the reorder chapters operation for Chapter organization.
pub fn reorder_chapters(
    request: ReorderChaptersRequest,
) -> Result<ReorderChaptersResponse, String> {
    let root = Path::new(&request.project_path);
    let mut manifest = read_manifest(root)?;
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

    let mut reordered = Vec::with_capacity(story_documents.len());
    let now = now_rfc3339();
    for (index, document_id) in request.ordered_document_ids.iter().enumerate() {
        let mut document = story_documents
            .iter()
            .find(|candidate| candidate.id == document_id.trim())
            .cloned()
            .ok_or_else(|| "Document was not found.".to_string())?;
        document.display_order = (index + 1) as i32;
        document.updated_at = now.clone();
        write_json_file(join_project_path(root, &document.metadata_path)?, &document)?;
        reordered.push(document);
    }

    manifest.updated_at = now_rfc3339();
    write_manifest(root, &manifest)?;

    Ok(ReorderChaptersResponse { documents: reordered, workspace: read_workspace(root)? })
}

/// Implements the write json file operation for Chapter organization.
fn write_json_file<T: serde::Serialize>(path: impl AsRef<Path>, value: &T) -> Result<(), String> {
    let contents = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{contents}\n")).map_err(|error| error.to_string())
}
