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

use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, LazyLock, Mutex,
    },
};

type SearchKey = (String, String);
/// A webview can cancel only its own requests. Neither query text nor project data is retained.
static SEARCHES: LazyLock<Mutex<HashMap<SearchKey, Arc<AtomicBool>>>> =
    LazyLock::new(Default::default);

/// A cancelled operation can finish its current read but must abandon later work.
#[tauri::command]
pub fn cancel_story_search(window: tauri::WebviewWindow, request_id: String) {
    if let Ok(active) = SEARCHES.lock() {
        if let Some(stop) = active.get(&(window.label().into(), request_id)) {
            stop.store(true, Ordering::Release);
        }
    }
}

/// Keep disk reads and rebuildable SQLite work off the webview event loop.
#[tauri::command]
pub async fn search_story_memory(
    request: StoryMemoryRequest,
    window: tauri::WebviewWindow,
    request_id: Option<String>,
) -> Result<StoryMemoryResponse, String> {
    let key =
        (window.label().to_owned(), request_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string()));
    let stop = Arc::new(AtomicBool::new(false));
    if let Some(old) =
        SEARCHES.lock().map_err(|_| "search_unavailable")?.insert(key.clone(), stop.clone())
    {
        old.store(true, Ordering::Release);
    }
    let flag = stop.clone();
    let result = super::project::project_io(move || {
        crate::services::search::memory::search_with_check(request, &|| {
            if flag.load(Ordering::Acquire) {
                Err("search_cancelled".into())
            } else {
                Ok(())
            }
        })
    })
    .await;
    let mut active = SEARCHES.lock().map_err(|_| "search_unavailable")?;
    if active.get(&key).is_some_and(|flag| Arc::ptr_eq(flag, &stop)) {
        active.remove(&key);
    }
    result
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

/// Share the current overlay list and source collection across separate continuity findings.
#[tauri::command]
pub async fn validate_story_groups(
    project_path: String,
    loaded_documents: Vec<crate::models::search_result::SearchLoadedDocument>,
    groups: Vec<ValidateStoryEvidenceRequest>,
) -> Result<Vec<EvidenceValidation>, String> {
    super::project::project_io(move || {
        crate::services::search::memory::validate_groups(project_path, loaded_documents, &groups)
    })
    .await
}
