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

    crate::services::project_store::project_lifecycle::manuscript_metadata_path(
        project_root,
        &story_id,
        "chapter",
    )?;
    ensure_folder(project_root, &Path::new("stories").join(&story_id).join("manuscript"))?;
    let document_id = unique_document_id(project_root, &story_id, title)?;
    let display_order = workspace_before
        .documents
        .iter()
        .filter(|document| document.story_id == story_id)
        .map(|document| document.display_order)
        .max()
        .unwrap_or(0)
        + 1;
    let now = now_rfc3339();
    let content_path = format!("stories/{story_id}/manuscript/{document_id}.md");
    let metadata_path = format!("stories/{story_id}/manuscript/{document_id}.json");
    let manuscript_root = project_root.join("stories").join(&story_id).join("manuscript");

    let document = ManuscriptDocument {
        id: document_id.clone(),
        story_id: story_id.clone(),
        title: title.to_string(),
        kind: request.kind.trim().to_lowercase(),
        status: request.status.trim().to_lowercase(),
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

    manifest.active_story_id = Some(story_id.clone());
    manifest.active_document_id = Some(document_id.clone());
    manifest.updated_at = now;
    structural::stage_manifest(&mut tx, project_root, raw, &manifest)?;
    tx.commit()?;

    let workspace = read_workspace(project_root)?;
    let active_document = read_document(project_root, &story_id, &document_id)?;

    Ok(CreateChapterResponse { document, workspace, active_document })
}

/// Implements the unique document id operation for Create chapters.
fn unique_document_id(project_root: &Path, story_id: &str, title: &str) -> Result<String, String> {
    let base = slugify(title);
    let mut candidate = base.clone();
    let mut suffix = 2;
    let folder = project_root.join("stories").join(story_id).join("manuscript");
    while occupied(&folder.join(format!("{candidate}.md")))?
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
