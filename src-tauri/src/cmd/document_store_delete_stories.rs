// Exposes Document store delete stories operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_delete_stories::{DeleteStoryRequest, DeleteStoryResponse};

/// Handles the delete story Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn delete_story(request: DeleteStoryRequest) -> Result<DeleteStoryResponse, String> {
    crate::services::document_store::delete_stories::delete_story(request)
}
