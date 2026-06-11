// Exposes Document store word and scene counts operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_word_and_scene_counts::{
    WordAndSceneCountsRequest, WordAndSceneCountsResponse,
};

/// Handles the word and scene counts Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn word_and_scene_counts(
    request: WordAndSceneCountsRequest,
) -> Result<WordAndSceneCountsResponse, String> {
    crate::services::document_store::word_and_scene_counts::word_and_scene_counts(request)
}
