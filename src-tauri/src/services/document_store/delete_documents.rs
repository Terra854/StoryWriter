// Implements manuscript and document-store behavior for Delete documents. Service functions
// own validation and workspace updates behind thin Tauri commands.
use std::fs;
use std::path::Path;

use crate::models::document_store_delete_documents::{
    DeleteDocumentRequest, DeleteDocumentResponse,
};
use crate::services::project_store::manifest_repository::{read_manifest, write_manifest};
use crate::services::project_store::path_safety::join_project_path;
use crate::services::project_store::project_lifecycle::{
    now_rfc3339, read_workspace, read_workspace_state, write_workspace_state,
};
use crate::services::project_store::workspace_state::WorkspaceStateTab;

/// Implements the delete document operation for Delete documents.
pub fn delete_document(request: DeleteDocumentRequest) -> Result<DeleteDocumentResponse, String> {
    let root = Path::new(&request.project_path);
    let mut manifest = read_manifest(root)?;
    let workspace_before = read_workspace(root)?;
    let story_id = request.story_id.trim();
    let document_id = request.document_id.trim();
    if story_id.is_empty() || document_id.is_empty() {
        return Err("Story and document ids are required before deleting a document.".to_string());
    }

    let document = workspace_before
        .documents
        .iter()
        .find(|candidate| candidate.story_id == story_id && candidate.id == document_id)
        .ok_or_else(|| "Document was not found.".to_string())?;

    remove_if_exists(join_project_path(root, &document.content_path)?)?;
    remove_if_exists(join_project_path(root, &document.metadata_path)?)?;

    let deleted_tab_id = format!("{story_id}:{document_id}");
    let manifest_active_was_deleted = manifest.active_story_id.as_deref() == Some(story_id)
        && manifest.active_document_id.as_deref() == Some(document_id);
    let mut state = read_workspace_state(root)?;
    let state_active_was_deleted = state.active_tab_id.as_deref() == Some(deleted_tab_id.as_str());
    state.open_tabs.retain(|tab| !(tab.story_id == story_id && tab.document_id == document_id));
    if state_active_was_deleted {
        state.active_tab_id = None;
    }
    state.active_tab_id = state.active_tab_id.filter(|active| {
        state.open_tabs.iter().any(|tab| tab_id(tab).as_deref() == Some(active.as_str()))
    });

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
    } else if manifest_active_was_deleted || state_active_was_deleted {
        let fallback = workspace_before
            .documents
            .iter()
            .filter(|candidate| !(candidate.story_id == story_id && candidate.id == document_id))
            .min_by_key(|candidate| {
                (if candidate.story_id == story_id { 0 } else { 1 }, candidate.display_order)
            });

        if let Some(next_document) = fallback {
            manifest.active_story_id = Some(next_document.story_id.clone());
            manifest.active_document_id = Some(next_document.id.clone());
            state.open_tabs.push(WorkspaceStateTab {
                kind: "manuscript".to_string(),
                story_id: next_document.story_id.clone(),
                document_id: next_document.id.clone(),
                entry_id: None,
            });
            state.active_tab_id = Some(format!("{}:{}", next_document.story_id, next_document.id));
            state.tabs_initialized = true;
        } else {
            manifest.active_story_id = workspace_before
                .stories
                .iter()
                .find(|story| story.id == story_id)
                .or_else(|| workspace_before.stories.first())
                .map(|story| story.id.clone());
            manifest.active_document_id = None;
        }
    }

    manifest.updated_at = now_rfc3339();
    write_workspace_state(root, &state)?;
    write_manifest(root, &manifest)?;

    Ok(DeleteDocumentResponse { workspace: read_workspace(root)? })
}

/// Implements the remove if exists operation for Delete documents.
fn remove_if_exists(path: impl AsRef<Path>) -> Result<(), String> {
    let path = path.as_ref();
    if path.exists() {
        fs::remove_file(path).map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Implements the tab id operation for Delete documents.
fn tab_id(tab: &WorkspaceStateTab) -> Option<String> {
    if tab.kind == "world_entry" {
        return tab.entry_id.as_deref().map(|entry_id| format!("world-entry:{entry_id}"));
    }
    Some(format!("{}:{}", tab.story_id, tab.document_id))
}
