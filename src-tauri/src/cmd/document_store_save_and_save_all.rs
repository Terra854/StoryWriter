//! In-process bulk save compatibility. The desktop records individual guarded acknowledgements.
use crate::models::document_store_save_and_save_all::{
    SaveAllDocumentsRequest, SaveAllDocumentsResponse,
};

/// Support old in-process fixture builders without exposing an unguarded desktop command.
pub fn save_all_documents(
    request: SaveAllDocumentsRequest,
) -> Result<SaveAllDocumentsResponse, String> {
    crate::services::document_store::save_and_save_all::save_all_documents(request)
}

/// Retain the old ordered validation for native callers only. A partial bulk error cannot
/// describe the completed items and must never be exposed as a desktop Save All operation.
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
