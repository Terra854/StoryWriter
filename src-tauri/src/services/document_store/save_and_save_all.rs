// Implements manuscript and document-store behavior for Save and save all. Service functions
// own validation and workspace updates behind thin Tauri commands.
use crate::models::document_store_save_and_save_all::{
    SaveAllDocumentsRequest, SaveAllDocumentsResponse, SaveAllGuards,
};
use crate::services::project_store::project_lifecycle;

/// Implements the save all documents operation for Save and save all.
pub fn save_all_documents(
    request: SaveAllDocumentsRequest,
) -> Result<SaveAllDocumentsResponse, String> {
    save_all_checked(request, None)
}

/// Validate guard cardinality before any write and preserve each tab's own attribution.
pub fn save_all_checked(
    request: SaveAllDocumentsRequest,
    guards: Option<SaveAllGuards>,
) -> Result<SaveAllDocumentsResponse, String> {
    if guards.as_ref().is_some_and(|items| items.len() != request.documents.len()) {
        return Err("Save All guards did not match submitted documents.".into());
    }
    let mut saved_documents = Vec::new();

    for (index, document) in request.documents.into_iter().enumerate() {
        let guard = guards.as_ref().map(|items| &items[index]);
        let story_id = document.story_id.trim();
        if story_id.is_empty() {
            return Err("Story id is required before saving all documents.".to_string());
        }

        let document_id = document.document_id.trim();
        if document_id.is_empty() {
            return Err("Document id is required before saving all documents.".to_string());
        }

        let saved = project_lifecycle::save_versioned_document(
            &request.project_path,
            story_id,
            document_id,
            &document.content,
            document.title.as_deref(),
            guard.and_then(|g| g.revision_source.as_deref()).unwrap_or("manual"),
            guard
                .and_then(|g| g.revision_summary.as_deref())
                .unwrap_or("Saved manuscript document"),
            guard.and_then(|g| g.expected_disk_version.as_deref()),
        )?;
        saved_documents.push(saved);
    }

    Ok(SaveAllDocumentsResponse { saved_count: saved_documents.len(), saved_documents })
}
