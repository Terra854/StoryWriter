// Exposes Document store story metadata operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_story_metadata::{
    UpdateStoryMetadataRequest, UpdateStoryMetadataResponse,
};

/// Handles the update story metadata Tauri command by validating inputs and delegating to
/// backend services.
pub fn update_story_metadata(
    request: UpdateStoryMetadataRequest,
) -> Result<UpdateStoryMetadataResponse, String> {
    crate::services::document_store::story_metadata::update_story_metadata(request)
}

/// Only guarded story metadata changes cross the renderer boundary.
pub mod ipc {
    use super::*;
    use crate::models::story::Story;
    /// A stale dialog cannot overwrite another writer's story fields.
    #[tauri::command]
    pub fn update_story_metadata(
        request: UpdateStoryMetadataRequest,
        reviewed: Story,
    ) -> Result<UpdateStoryMetadataResponse, String> {
        crate::services::document_store::story_metadata::update_checked(request, Some(reviewed))
    }
}
