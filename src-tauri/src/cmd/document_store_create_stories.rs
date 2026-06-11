// Exposes Document store create stories operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_create_stories::{CreateStoryRequest, CreateStoryResponse};

/// Handles the create story Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn create_story(request: CreateStoryRequest) -> Result<CreateStoryResponse, String> {
    crate::services::document_store::create_stories::create_story(request)
}
