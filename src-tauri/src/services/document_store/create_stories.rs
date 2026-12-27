// Implements manuscript and document-store behavior for Create stories. Service functions own
// validation and workspace updates behind thin Tauri commands.
use std::fs;
use std::path::Path;

use time::OffsetDateTime;

use super::{
    retired::is_retired,
    structural::{self, ensure_folder, occupied, pretty},
};
use crate::models::document_store_create_stories::{CreateStoryRequest, CreateStoryResponse};
use crate::models::manuscript_document::ManuscriptDocument;
use crate::models::story::Story;
use crate::services::project_store::atomic_write::SaveTransaction;
use crate::services::project_store::project_lifecycle::{read_document, read_workspace};

/// Implements the create story operation for Create stories.
pub fn create_story(request: CreateStoryRequest) -> Result<CreateStoryResponse, String> {
    let project_root = Path::new(&request.project_path);
    let name = request.name.trim();
    if name.is_empty() {
        return Err("Story title is required.".to_string());
    }

    let mut tx = SaveTransaction::begin(project_root)?;
    let (mut manifest, raw) = structural::manifest(project_root)?;
    let workspace_before = read_workspace(project_root)?;
    ensure_folder(project_root, Path::new("stories"))?;
    let story_id = unique_story_id(project_root, name)?;
    let document_id = "chapter-1".to_string();
    let display_order =
        workspace_before.stories.iter().map(|story| story.display_order).max().unwrap_or(0) + 1;
    let now = now_rfc3339();

    let story = Story {
        id: story_id.clone(),
        project_id: manifest.id.clone(),
        name: name.to_string(),
        kind: request.kind.trim().to_lowercase(),
        status: request.status.trim().to_lowercase(),
        logline: request.logline.trim().to_string(),
        timeline_anchor: request.timeline_anchor.filter(|value| !value.trim().is_empty()),
        display_order,
    };

    let story_root = project_root.join("stories").join(&story_id);
    let manuscript_root = story_root.join("manuscript");
    // Reserve the story directory exclusively. Never adopt an orphaned tree.
    fs::create_dir(&story_root).map_err(|e| e.to_string())?;
    ensure_folder(project_root, &Path::new("stories").join(&story_id).join("manuscript"))?;
    tx.stage(&story_root.join("story.json"), None, pretty(&story)?)?;
    tx.stage(&story_root.join("outline.json"), None, "[]\n".into())?;

    let content_path = format!("stories/{story_id}/manuscript/{document_id}.md");
    let metadata_path = format!("stories/{story_id}/manuscript/{document_id}.json");
    let document = ManuscriptDocument {
        id: document_id.clone(),
        story_id: story_id.clone(),
        title: "Chapter 1".to_string(),
        kind: "chapter".to_string(),
        status: "draft".to_string(),
        content_path: content_path.clone(),
        metadata_path,
        display_order: 1,
        word_count: 0,
        scene_count: 0,
        entity_links: Vec::new(),
        pinned: false,
        created_at: now.clone(),
        updated_at: now.clone(),
        last_saved_at: None,
    };
    tx.stage(&project_root.join(content_path), None, String::new())?;
    tx.stage(&manuscript_root.join(format!("{document_id}.json")), None, pretty(&document)?)?;

    manifest.active_story_id = Some(story_id.clone());
    manifest.active_document_id = Some(document_id.clone());
    manifest.updated_at = now;
    structural::stage_manifest(&mut tx, project_root, raw, &manifest)?;
    tx.commit()?;

    let workspace = read_workspace(project_root)?;
    let active_document = read_document(project_root, &story_id, &document_id)?;

    Ok(CreateStoryResponse { story, workspace, active_document })
}

/// Implements the unique story id operation for Create stories.
fn unique_story_id(project_root: &Path, name: &str) -> Result<String, String> {
    let base = slugify(name);
    let mut candidate = format!("story-{base}");
    let mut suffix = 2;
    while occupied(&project_root.join("stories").join(&candidate))?
        || is_retired(project_root, "story", None, &candidate)?
        || is_retired(project_root, "manuscript", Some(&candidate), "chapter-1")?
    {
        candidate = format!("story-{base}-{suffix}");
        suffix += 1;
    }
    Ok(candidate)
}

/// Implements the slugify operation for Create stories.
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
        "untitled".to_string()
    } else {
        trimmed
    }
}

/// Implements the now rfc3339 operation for Create stories.
fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".to_string())
}
