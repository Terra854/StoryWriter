// Implements manuscript and document-store behavior for Delete stories. Service functions own
// validation and workspace updates behind thin Tauri commands.
use std::fs;
use std::path::Path;

use crate::models::document_store_delete_stories::{DeleteStoryRequest, DeleteStoryResponse};
use crate::services::project_store::manifest_repository::{read_manifest, write_manifest};
use crate::services::project_store::path_safety::join_project_path;
use crate::services::project_store::project_lifecycle::{
    now_rfc3339, read_workspace, read_workspace_state, write_workspace_state,
};

/// Implements the delete story operation for Delete stories.
pub fn delete_story(request: DeleteStoryRequest) -> Result<DeleteStoryResponse, String> {
    let root = Path::new(&request.project_path);
    let mut manifest = read_manifest(root)?;
    let workspace_before = read_workspace(root)?;
    let story_id = request.story_id.trim();
    if story_id.is_empty() {
        return Err("Story id is required before deleting a story.".to_string());
    }

    let story = workspace_before
        .stories
        .iter()
        .find(|candidate| candidate.id == story_id)
        .ok_or_else(|| "Story was not found.".to_string())?;
    let story_path = join_project_path(root, format!("stories/{}", story.id))?;
    if story_path.exists() {
        fs::remove_dir_all(&story_path).map_err(|error| error.to_string())?;
    }

    let mut state = read_workspace_state(root)?;
    state.open_tabs.retain(|tab| tab.story_id != story.id);
    state.active_tab_id = state.active_tab_id.filter(|active| {
        state.open_tabs.iter().any(|tab| tab_id(tab).as_deref() == Some(active.as_str()))
    });

    if state.active_tab_id.is_none() {
        state.active_tab_id = state.open_tabs.first().and_then(tab_id);
    }

    if let Some(active_tab_id) = state.active_tab_id.as_deref() {
        if let Some(tab) =
            state.open_tabs.iter().find(|tab| tab_id(tab).as_deref() == Some(active_tab_id))
        {
            if tab.kind == "manuscript" {
                manifest.active_story_id = Some(tab.story_id.clone());
                manifest.active_document_id = Some(tab.document_id.clone());
            } else {
                manifest.active_story_id = None;
                manifest.active_document_id = None;
            }
        }
    } else {
        let fallback = workspace_before
            .documents
            .iter()
            .filter(|document| document.story_id != story.id)
            .min_by_key(|document| document.display_order);
        if let Some(document) = fallback {
            manifest.active_story_id = Some(document.story_id.clone());
            manifest.active_document_id = Some(document.id.clone());
            state.open_tabs.push(
                crate::services::project_store::workspace_state::WorkspaceStateTab {
                    kind: "manuscript".to_string(),
                    story_id: document.story_id.clone(),
                    document_id: document.id.clone(),
                    entry_id: None,
                },
            );
            state.active_tab_id = Some(format!("{}:{}", document.story_id, document.id));
            state.tabs_initialized = true;
        } else {
            manifest.active_story_id = None;
            manifest.active_document_id = None;
        }
    }

    manifest.updated_at = now_rfc3339();
    write_workspace_state(root, &state)?;
    write_manifest(root, &manifest)?;

    Ok(DeleteStoryResponse { workspace: read_workspace(root)? })
}

/// Implements the tab id operation for Delete stories.
fn tab_id(
    tab: &crate::services::project_store::workspace_state::WorkspaceStateTab,
) -> Option<String> {
    if tab.kind == "world_entry" {
        return tab.entry_id.as_deref().map(|entry_id| format!("world-entry:{entry_id}"));
    }
    Some(format!("{}:{}", tab.story_id, tab.document_id))
}
