// Implements manuscript and document-store behavior for Save and save all. Service functions
// own validation and workspace updates behind thin Tauri commands.
use crate::models::document_store_save_and_save_all::{
    SaveAllDocumentsRequest, SaveAllDocumentsResponse,
};
use crate::services::project_store::project_lifecycle;

/// Implements the save all documents operation for Save and save all.
pub fn save_all_documents(
    request: SaveAllDocumentsRequest,
) -> Result<SaveAllDocumentsResponse, String> {
    let mut saved_documents = Vec::new();

    for document in request.documents {
        let story_id = document.story_id.trim();
        if story_id.is_empty() {
            return Err("Story id is required before saving all documents.".to_string());
        }

        let document_id = document.document_id.trim();
        if document_id.is_empty() {
            return Err("Document id is required before saving all documents.".to_string());
        }

        let saved = project_lifecycle::save_document_with_title(
            &request.project_path,
            story_id,
            document_id,
            &document.content,
            document.title.as_deref(),
        )?;
        saved_documents.push(saved);
    }

    Ok(SaveAllDocumentsResponse { saved_count: saved_documents.len(), saved_documents })
}
