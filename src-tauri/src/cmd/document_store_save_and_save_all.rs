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
    // Reject an incomplete guard set before allowing even the first document to publish.
    let versions = guards.as_deref().unwrap_or_default();
    if versions.len() != request.documents.len() {
        return Err("save_conflict: Refresh every document before saving all.".into());
    }
    for guard in versions {
        super::project::reviewed_write_version(guard.expected_disk_version.as_deref())?;
    }
    crate::services::document_store::save_and_save_all::save_all_checked(request, guards)
}
