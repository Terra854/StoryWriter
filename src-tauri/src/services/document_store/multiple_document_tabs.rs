// Implements manuscript and document-store behavior for Multiple document tabs. Service
// functions own validation and workspace updates behind thin Tauri commands.
use crate::models::document_store_multiple_document_tabs::{
    DocumentTabView, MultipleDocumentTabsRequest, MultipleDocumentTabsResponse,
};
use crate::models::project_workspace::ProjectDocumentContent;
use crate::services::project_store::project_lifecycle;

/// Implements the open document tab operation for Multiple document tabs.
pub fn open_document_tab(
    request: MultipleDocumentTabsRequest,
) -> Result<MultipleDocumentTabsResponse, String> {
    let story_id = request.story_id.trim();
    if story_id.is_empty() {
        return Err("Story id is required before opening a document tab.".to_string());
    }

    let document_id = request.document_id.trim();
    if document_id.is_empty() {
        return Err("Document id is required before opening a document tab.".to_string());
    }

    let active_document =
        project_lifecycle::focus_document(request.project_path, story_id, document_id)?;
    let active_tab_id = document_tab_id(story_id, document_id);
    let open_tabs = vec![tab_from_document(&active_document, true)];

    Ok(MultipleDocumentTabsResponse { active_document, open_tabs, active_tab_id })
}

/// Implements the tab from document operation for Multiple document tabs.
fn tab_from_document(document: &ProjectDocumentContent, active: bool) -> DocumentTabView {
    DocumentTabView {
        id: document_tab_id(&document.story_id, &document.document_id),
        story_id: document.story_id.clone(),
        document_id: document.document_id.clone(),
        title: document.title.clone(),
        dirty: false,
        active,
        word_count: document.word_count,
        scene_count: document.scene_count,
        last_saved_at: document.last_saved_at.clone(),
    }
}

/// Implements the document tab id operation for Multiple document tabs.
fn document_tab_id(story_id: &str, document_id: &str) -> String {
    format!("{story_id}:{document_id}")
}
