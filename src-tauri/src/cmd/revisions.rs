// Exposes Revisions operations as Tauri commands. Command functions deserialize renderer
// payloads, delegate to services, and return frontend-safe errors.
use crate::models::revision::{
    ListRevisionsRequest, ListRevisionsResponse, PreviewRevisionRequest, PreviewRevisionResponse,
    RestoreRevisionRequest, RestoreRevisionResponse,
};

/// Handles the revision command status Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn revision_command_status() -> &'static str {
    "revision commands registered"
}

/// Handles the list revisions Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn list_revisions(request: ListRevisionsRequest) -> Result<ListRevisionsResponse, String> {
    crate::services::revisions::revision_history::list_revisions(request)
}

/// Handles the preview revision Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn preview_revision(
    request: PreviewRevisionRequest,
) -> Result<PreviewRevisionResponse, String> {
    crate::services::revisions::revision_history::preview_revision(request)
}

/// Handles the restore revision Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn restore_revision(
    request: RestoreRevisionRequest,
) -> Result<RestoreRevisionResponse, String> {
    crate::services::revisions::revision_history::restore_revision(request)
}
