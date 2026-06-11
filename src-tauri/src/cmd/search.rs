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
