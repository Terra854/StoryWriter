// Implements manuscript and document-store behavior for Delete documents. Service functions
// own validation and workspace updates behind thin Tauri commands.
use crate::services::document_store::trash::{select_survivor, Deletion};
use std::path::Path;

use crate::models::document_store_delete_documents::{
    DeleteDocumentRequest, DeleteDocumentResponse,
};
use crate::services::project_store::project_lifecycle::{now_rfc3339, read_workspace};
use crate::services::project_store::workspace_state::WorkspaceStateTab;

/// Archive the chapter and repair only the tabs belonging to its qualified owner.
pub fn delete_document(request: DeleteDocumentRequest) -> Result<DeleteDocumentResponse, String> {
    let root = Path::new(&request.project_path);
    let deletion = Deletion::begin(root)?;
    let mut manifest = deletion.manifest()?;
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

    let deleted_tab_id = format!("{story_id}:{document_id}");
    let manifest_active_was_deleted = manifest.active_story_id.as_deref() == Some(story_id)
        && manifest.active_document_id.as_deref() == Some(document_id);
    let mut state = deletion.session()?;
    let state_active_was_deleted = state.active_tab_id.as_deref() == Some(deleted_tab_id.as_str());
    state.open_tabs.retain(|tab| {
        !(tab.kind == "manuscript" && tab.story_id == story_id && tab.document_id == document_id)
    });
    if !select_survivor(&mut manifest, &mut state)
        && (manifest_active_was_deleted || state_active_was_deleted)
    {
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
    deletion.remove(
        "manuscript",
        Some(story_id),
        document_id,
        &document.title,
        &manifest,
        &state,
    )?;

    Ok(DeleteDocumentResponse { workspace: read_workspace(root)? })
}
