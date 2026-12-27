// Implements manuscript and document-store behavior for Story metadata. Service functions own
// validation and workspace updates behind thin Tauri commands.
use std::fs;
use std::path::Path;

use super::structural;
use crate::models::document_store_story_metadata::{
    UpdateStoryMetadataRequest, UpdateStoryMetadataResponse,
};
use crate::models::story::Story;
use crate::services::project_store::atomic_write::SaveTransaction;
use crate::services::project_store::path_safety::join_project_path;
use crate::services::project_store::project_lifecycle::{now_rfc3339, read_workspace};

/// Implements the update story metadata operation for Story metadata.
pub fn update_story_metadata(
    request: UpdateStoryMetadataRequest,
) -> Result<UpdateStoryMetadataResponse, String> {
    update_checked(request, None)
}

/// Compare the reviewed story with the locked, on-disk owner before changing its fields.
pub fn update_checked(
    request: UpdateStoryMetadataRequest,
    reviewed: Option<Story>,
) -> Result<UpdateStoryMetadataResponse, String> {
    let root = Path::new(&request.project_path);
    let mut tx = SaveTransaction::begin(root)?;
    let (mut manifest, raw_manifest) = structural::manifest(root)?;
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

    crate::services::project_store::project_lifecycle::manuscript_metadata_path(
        root, story_id, "chapter",
    )?;
    let path = join_project_path(root, format!("stories/{story_id}/story.json"))?;
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let current: Story = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    if current.project_id != manifest.id
        || &current != existing_story
        || reviewed.as_ref().is_some_and(|before| *before != current)
    {
        return Err(
            "save_conflict: Story metadata changed. Refresh and review before editing.".into()
        );
    }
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

    let after = structural::merged(&raw, serde_json::json!(&story))?;
    tx.stage(&path, Some(raw), after)?;
    manifest.updated_at = now_rfc3339();
    structural::stage_manifest(&mut tx, root, raw_manifest, &manifest)?;
    tx.commit()?;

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
