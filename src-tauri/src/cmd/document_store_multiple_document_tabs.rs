// Exposes Document store multiple document tabs operations as Tauri commands. Command
// functions deserialize renderer payloads, delegate to services, and return frontend-safe
// errors.
use crate::models::document_store_multiple_document_tabs::{
    MultipleDocumentTabsRequest, MultipleDocumentTabsResponse,
};

/// Handles the open document tab Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn open_document_tab(
    request: MultipleDocumentTabsRequest,
) -> Result<MultipleDocumentTabsResponse, String> {
    crate::services::document_store::multiple_document_tabs::open_document_tab(request)
}
