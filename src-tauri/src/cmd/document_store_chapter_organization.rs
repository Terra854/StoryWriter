// Exposes Document store chapter organization operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_chapter_organization::{
    RenameChapterRequest, RenameChapterResponse, ReorderChaptersRequest, ReorderChaptersResponse,
};

/// Handles the rename chapter Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn rename_chapter(request: RenameChapterRequest) -> Result<RenameChapterResponse, String> {
    crate::services::document_store::chapter_organization::rename_chapter(request)
}

/// Handles the reorder chapters Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn reorder_chapters(
    request: ReorderChaptersRequest,
) -> Result<ReorderChaptersResponse, String> {
    crate::services::document_store::chapter_organization::reorder_chapters(request)
}
