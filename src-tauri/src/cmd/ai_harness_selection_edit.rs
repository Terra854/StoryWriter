// Exposes Ai harness selection edit operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::ai_harness_selection_edit::{SelectionEditRequest, SelectionEditResponse};

/// Handles the rewrite selection Tauri command by delegating to the service layer.
#[tauri::command]
pub async fn rewrite_selection(
    request: SelectionEditRequest,
) -> Result<SelectionEditResponse, String> {
    crate::services::ai_harness::selection_edit::rewrite_selection(request).await
}

/// Handles the expand selection Tauri command by delegating to the service layer.
#[tauri::command]
pub async fn expand_selection(
    request: SelectionEditRequest,
) -> Result<SelectionEditResponse, String> {
    crate::services::ai_harness::selection_edit::expand_selection(request).await
}

/// Handles the condense selection Tauri command by delegating to the service layer.
#[tauri::command]
pub async fn condense_selection(
    request: SelectionEditRequest,
) -> Result<SelectionEditResponse, String> {
    crate::services::ai_harness::selection_edit::condense_selection(request).await
}
