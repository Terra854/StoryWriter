// Exposes Document store story metadata operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_story_metadata::{
    UpdateStoryMetadataRequest, UpdateStoryMetadataResponse,
};

/// Handles the update story metadata Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn update_story_metadata(
    request: UpdateStoryMetadataRequest,
) -> Result<UpdateStoryMetadataResponse, String> {
    crate::services::document_store::story_metadata::update_story_metadata(request)
}
