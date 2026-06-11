// Exposes Document store edit manuscript text operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_edit_manuscript_text::{
    EditManuscriptTextRequest, EditManuscriptTextResponse,
};

/// Handles the edit manuscript text Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn edit_manuscript_text(
    request: EditManuscriptTextRequest,
) -> Result<EditManuscriptTextResponse, String> {
    crate::services::document_store::edit_manuscript_text::edit_manuscript_text(request)
}
