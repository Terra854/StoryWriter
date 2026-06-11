// Exposes Document store create chapters operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_create_chapters::{CreateChapterRequest, CreateChapterResponse};

/// Handles the create chapter Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn create_chapter(request: CreateChapterRequest) -> Result<CreateChapterResponse, String> {
    crate::services::document_store::create_chapters::create_chapter(request)
}
