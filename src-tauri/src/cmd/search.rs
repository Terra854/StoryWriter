// Exposes Search operations as Tauri commands. Command functions deserialize renderer
// payloads, delegate to services, and return frontend-safe errors.
use crate::models::search_result::{
    SearchFilterOptionsRequest, SearchFilterOptionsResponse, SearchQueryRequest, SearchResponse,
};

/// Handles the search project Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn search_project(request: SearchQueryRequest) -> Result<SearchResponse, String> {
    crate::services::search::index::search_project(request)
}

/// Handles the search filters Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn search_filters(
    request: SearchFilterOptionsRequest,
) -> Result<SearchFilterOptionsResponse, String> {
    crate::services::search::index::search_filter_options(request)
}

/// Handles the semantic search Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn semantic_search(request: SearchQueryRequest) -> Result<SearchResponse, String> {
    crate::services::search::index::search_project(request)
}

use crate::models::search_result::{
    EvidenceValidation, StoryMemoryRequest, StoryMemoryResponse, ValidateStoryEvidenceRequest,
};

/// Keep disk reads and rebuildable SQLite work off the webview event loop.
#[tauri::command]
pub async fn search_story_memory(
    request: StoryMemoryRequest,
) -> Result<StoryMemoryResponse, String> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::services::search::memory::search_story_memory(request)
    })
    .await
    .map_err(|_| "search_unavailable".to_owned())?
}

/// Recheck current files and any open overlays immediately before navigating or applying evidence.
#[tauri::command]
pub async fn validate_story_evidence(
    request: ValidateStoryEvidenceRequest,
) -> Result<EvidenceValidation, String> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::services::search::memory::validate_story_evidence(request)
    })
    .await
    .map_err(|_| "evidence_unavailable".to_owned())?
}
