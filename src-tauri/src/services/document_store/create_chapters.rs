// Implements manuscript and document-store behavior for Create chapters. Service functions own
// validation and workspace updates behind thin Tauri commands.
use crate::services::project_store::project_lifecycle::{scene_count, word_count};
use std::path::Path;

use time::OffsetDateTime;

use super::{
    retired::is_retired,
    structural::{self, ensure_folder, occupied, pretty},
};
use crate::models::document_store_create_chapters::{CreateChapterRequest, CreateChapterResponse};
use crate::models::manuscript_document::ManuscriptDocument;
use crate::services::project_store::atomic_write::SaveTransaction;
use crate::services::project_store::project_lifecycle::{read_document, read_workspace};

/// Implements the create chapter operation for Create chapters.
pub fn create_chapter(request: CreateChapterRequest) -> Result<CreateChapterResponse, String> {
    create_chapter_with_content(request, "")
}

/// Imports supply the initial body before any empty document can become visible.
pub(crate) fn create_chapter_with_content(
    request: CreateChapterRequest,
    content: &str,
) -> Result<CreateChapterResponse, String> {
    let project_root = Path::new(&request.project_path);
    let title = request.title.trim();
    if title.is_empty() {
        return Err("Chapter title is required.".to_string());
    }

    let mut tx = SaveTransaction::begin(project_root)?;
    let (mut manifest, raw) = structural::manifest(project_root)?;
    let workspace_before = read_workspace(project_root)?;
    let story_id = request
        .story_id
        .filter(|value| !value.trim().is_empty())
        .or_else(|| manifest.active_story_id.clone())
        .or_else(|| workspace_before.stories.first().map(|story| story.id.clone()))
        .ok_or_else(|| "Create a story before adding chapters.".to_string())?;

    if !workspace_before.stories.iter().any(|story| story.id == story_id) {
        return Err("Selected story does not exist.".to_string());
    }

    let display_order = workspace_before
        .documents
        .iter()
        .filter(|d| d.story_id == story_id)
        .map(|d| d.display_order)
        .max()
        .unwrap_or(0)
        .checked_add(1)
        .ok_or("No more chapter positions.")?;
    let document = stage_chapter(
        &mut tx,
        project_root,
        &story_id,
        title,
        content,
        display_order,
        (&request.kind, &request.status),
        &Default::default(),
    )?;
    let document_id = document.id.clone();
    let now = document.updated_at.clone();
    manifest.active_story_id = Some(story_id.clone());
    manifest.active_document_id = Some(document_id.clone());
    manifest.updated_at = now;
    structural::stage_manifest(&mut tx, project_root, raw, &manifest)?;
    tx.commit()?;

    let workspace = read_workspace(project_root)?;
    let active_document = read_document(project_root, &story_id, &document_id)?;

    Ok(CreateChapterResponse { document, workspace, active_document })
}

/// Reserve the body and metadata together. Imports choose order and keep existing editor focus.
pub(crate) fn stage_chapter(
    tx: &mut SaveTransaction<'_>,
    project_root: &Path,
    story_id: &str,
    title: &str,
    content: &str,
    display_order: i32,
    (kind, status): (&str, &str),
    reserved: &std::collections::HashSet<String>,
) -> Result<ManuscriptDocument, String> {
    crate::services::project_store::project_lifecycle::manuscript_metadata_path(
        project_root,
        story_id,
        "chapter",
    )?;
    ensure_folder(project_root, &Path::new("stories").join(story_id).join("manuscript"))?;
    let document_id = unique_document_id(project_root, story_id, title, reserved)?;
    let now = now_rfc3339();
    let content_path = format!("stories/{story_id}/manuscript/{document_id}.md");
    let metadata_path = format!("stories/{story_id}/manuscript/{document_id}.json");
    let manuscript_root = project_root.join("stories").join(story_id).join("manuscript");

    let document = ManuscriptDocument {
        id: document_id.clone(),
        story_id: story_id.to_owned(),
        title: title.to_string(),
        kind: kind.trim().to_lowercase(),
        status: status.trim().to_lowercase(),
        content_path: content_path.clone(),
        metadata_path,
        display_order,
        word_count: word_count(content),
        scene_count: scene_count(content),
        entity_links: Vec::new(),
        pinned: false,
        created_at: now.clone(),
        updated_at: now.clone(),
        last_saved_at: (!content.is_empty()).then(|| now.clone()),
    };

    tx.stage(&project_root.join(content_path), None, content.to_owned())?;
    tx.stage(&manuscript_root.join(format!("{document_id}.json")), None, pretty(&document)?)?;

    Ok(document)
}

/// Stamp the imported batch without changing the author's current tab or chapter.
pub(crate) fn stage_import_timestamp(
    root: &Path,
    tx: &mut SaveTransaction<'_>,
    project_id: &str,
) -> Result<(), String> {
    let (mut manifest, raw) = structural::manifest(root)?;
    if manifest.id != project_id {
        return Err("The import project changed. Review again.".into());
    }
    manifest.updated_at = now_rfc3339();
    structural::stage_manifest(tx, root, raw, &manifest)
}

/// Implements the unique document id operation for Create chapters.
fn unique_document_id(
    project_root: &Path,
    story_id: &str,
    title: &str,
    reserved: &std::collections::HashSet<String>,
) -> Result<String, String> {
    let mut base = slugify(title);
    // Keep readable titles in metadata while leaving space for filename suffixes on every platform.
    base.truncate(96);
    // Windows device names remain reserved even when followed by a .md or .json extension.
    if matches!(base.as_str(), "con" | "aux" | "prn" | "nul")
        || matches!(
            base.as_bytes(),
            [b'c', b'o', b'm', b'1'..=b'9'] | [b'l', b'p', b't', b'1'..=b'9']
        )
    {
        base.insert_str(0, "chapter-");
    }
    let mut candidate = base.clone();
    let mut suffix = 2;
    let folder = project_root.join("stories").join(story_id).join("manuscript");
    while reserved.contains(&candidate)
        || occupied(&folder.join(format!("{candidate}.md")))?
        || occupied(&folder.join(format!("{candidate}.json")))?
        || is_retired(project_root, "manuscript", Some(story_id), &candidate)?
    {
        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
    Ok(candidate)
}

/// Implements the slugify operation for Create chapters.
fn slugify(value: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in value.chars().flat_map(|ch| ch.to_lowercase()) {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "chapter".to_string()
    } else {
        trimmed
    }
}

/// Implements the now rfc3339 operation for Create chapters.
fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".to_string())
}
