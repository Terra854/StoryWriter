// Implements manuscript and document-store behavior for Story metadata. Service functions own
// validation and workspace updates behind thin Tauri commands.
use std::fs;
use std::path::Path;

use crate::models::document_store_story_metadata::{
    UpdateStoryMetadataRequest, UpdateStoryMetadataResponse,
};
use crate::models::story::Story;
use crate::services::project_store::manifest_repository::{read_manifest, write_manifest};
use crate::services::project_store::path_safety::join_project_path;
use crate::services::project_store::project_lifecycle::{now_rfc3339, read_workspace};

/// Implements the update story metadata operation for Story metadata.
pub fn update_story_metadata(
    request: UpdateStoryMetadataRequest,
) -> Result<UpdateStoryMetadataResponse, String> {
    let root = Path::new(&request.project_path);
    let mut manifest = read_manifest(root)?;
    let workspace_before = read_workspace(root)?;
    let story_id = request.story_id.trim();
    let name = request.name.trim();
    if story_id.is_empty() {
        return Err("Story id is required before updating story metadata.".to_string());
    }
    if name.is_empty() {
        return Err("Story title is required.".to_string());
    }

    let existing_story = workspace_before
        .stories
        .iter()
        .find(|candidate| candidate.id == story_id)
        .ok_or_else(|| "Story was not found.".to_string())?;

    let story = Story {
        id: existing_story.id.clone(),
        project_id: existing_story.project_id.clone(),
        name: name.to_string(),
        kind: normalize_label(&request.kind, "novel"),
        status: normalize_label(&request.status, "draft"),
        logline: request.logline.trim().to_string(),
        timeline_anchor: normalize_optional(request.timeline_anchor),
        display_order: existing_story.display_order,
    };

    write_json_file(join_project_path(root, format!("stories/{story_id}/story.json"))?, &story)?;
    manifest.updated_at = now_rfc3339();
    write_manifest(root, &manifest)?;

    Ok(UpdateStoryMetadataResponse { story, workspace: read_workspace(root)? })
}

/// Implements the normalize label operation for Story metadata.
fn normalize_label(value: &str, fallback: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_lowercase()
    }
}

/// Implements the normalize optional operation for Story metadata.
fn normalize_optional(value: Option<String>) -> Option<String> {
    value.and_then(|candidate| {
        let trimmed = candidate.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

/// Implements the write json file operation for Story metadata.
fn write_json_file<T: serde::Serialize>(path: impl AsRef<Path>, value: &T) -> Result<(), String> {
    let contents = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{contents}\n")).map_err(|error| error.to_string())
}
