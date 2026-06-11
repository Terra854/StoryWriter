// Exposes Document store delete documents operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_delete_documents::{
    DeleteDocumentRequest, DeleteDocumentResponse,
};

/// Handles the delete document Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn delete_document(request: DeleteDocumentRequest) -> Result<DeleteDocumentResponse, String> {
    crate::services::document_store::delete_documents::delete_document(request)
}
