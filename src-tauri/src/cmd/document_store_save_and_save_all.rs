// Exposes Document store save and save all operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_save_and_save_all::{
    SaveAllDocumentsRequest, SaveAllDocumentsResponse,
};

/// Handles the save all documents Tauri command by validating inputs and delegating to backend
/// services.
pub fn save_all_documents(
    request: SaveAllDocumentsRequest,
) -> Result<SaveAllDocumentsResponse, String> {
    crate::services::document_store::save_and_save_all::save_all_documents(request)
}

/// Forward ordered editor preconditions without changing the underlying request literal.
#[tauri::command(rename = "save_all_documents")]
pub fn save_all_documents_checked(
    request: SaveAllDocumentsRequest,
    guards: Option<crate::models::document_store_save_and_save_all::SaveAllGuards>,
) -> Result<SaveAllDocumentsResponse, String> {
    crate::services::document_store::save_and_save_all::save_all_checked(request, guards)
}
