// Implements manuscript and document-store behavior for Create chapters. Service functions own
// validation and workspace updates behind thin Tauri commands.
use std::fs;
use std::path::Path;

use time::OffsetDateTime;

use crate::models::document_store_create_chapters::{CreateChapterRequest, CreateChapterResponse};
use crate::models::manuscript_document::ManuscriptDocument;
use crate::services::project_store::manifest_repository::{read_manifest, write_manifest};
use crate::services::project_store::project_lifecycle::{read_document, read_workspace};

/// Implements the create chapter operation for Create chapters.
pub fn create_chapter(request: CreateChapterRequest) -> Result<CreateChapterResponse, String> {
    let project_root = Path::new(&request.project_path);
    let title = request.title.trim();
    if title.is_empty() {
        return Err("Chapter title is required.".to_string());
    }

    let mut manifest = read_manifest(project_root)?;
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

    let document_id = unique_document_id(project_root, &story_id, title);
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
    fs::create_dir_all(&manuscript_root).map_err(|error| error.to_string())?;

    let document = ManuscriptDocument {
        id: document_id.clone(),
        story_id: story_id.clone(),
        title: title.to_string(),
        kind: request.kind.trim().to_lowercase(),
        status: request.status.trim().to_lowercase(),
        content_path: content_path.clone(),
        metadata_path,
        display_order,
        word_count: 0,
        scene_count: 0,
        entity_links: Vec::new(),
        pinned: false,
        created_at: now.clone(),
        updated_at: now.clone(),
        last_saved_at: None,
    };

    fs::write(project_root.join(content_path), "").map_err(|error| error.to_string())?;
    write_json_file(manuscript_root.join(format!("{document_id}.json")), &document)?;

    manifest.active_story_id = Some(story_id.clone());
    manifest.active_document_id = Some(document_id.clone());
    manifest.updated_at = now;
    write_manifest(project_root, &manifest)?;

    let workspace = read_workspace(project_root)?;
    let active_document = read_document(project_root, &story_id, &document_id)?;

    Ok(CreateChapterResponse { document, workspace, active_document })
}

/// Implements the unique document id operation for Create chapters.
fn unique_document_id(project_root: &Path, story_id: &str, title: &str) -> String {
    let base = slugify(title);
    let mut candidate = base.clone();
    let mut suffix = 2;
    while project_root
        .join("stories")
        .join(story_id)
        .join("manuscript")
        .join(format!("{candidate}.json"))
        .exists()
    {
        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
    candidate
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

/// Implements the write json file operation for Create chapters.
fn write_json_file<T: serde::Serialize>(path: impl AsRef<Path>, value: &T) -> Result<(), String> {
    let contents = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{contents}\n")).map_err(|error| error.to_string())
}
