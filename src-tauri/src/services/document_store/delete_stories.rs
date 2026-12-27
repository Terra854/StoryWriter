// Implements manuscript and document-store behavior for Delete stories. Service functions own
// validation and workspace updates behind thin Tauri commands.
use crate::services::document_store::trash::{select_survivor, Deletion};
use std::path::Path;

use crate::models::document_store_delete_stories::{DeleteStoryRequest, DeleteStoryResponse};
use crate::services::project_store::project_lifecycle::{now_rfc3339, read_workspace};

/// Archive the complete story tree and select a surviving tab in another owner.
pub fn delete_story(request: DeleteStoryRequest) -> Result<DeleteStoryResponse, String> {
    let root = Path::new(&request.project_path);
    let deletion = Deletion::begin(root)?;
    let mut manifest = deletion.manifest()?;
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
    let mut state = deletion.session()?;
    state.open_tabs.retain(|tab| tab.kind != "manuscript" || tab.story_id != story.id);
    if !select_survivor(&mut manifest, &mut state) {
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
    deletion.remove("story", None, story_id, &story.name, &manifest, &state)?;

    Ok(DeleteStoryResponse { workspace: read_workspace(root)? })
}
