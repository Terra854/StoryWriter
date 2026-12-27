// Exposes Document store chapter organization operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::document_store_chapter_organization::{
    RenameChapterRequest, RenameChapterResponse, ReorderChaptersRequest, ReorderChaptersResponse,
};

/// Handles the rename chapter Tauri command by validating inputs and delegating to backend
/// services.
pub fn rename_chapter(request: RenameChapterRequest) -> Result<RenameChapterResponse, String> {
    crate::services::document_store::chapter_organization::rename_chapter(request)
}

/// Handles the reorder chapters Tauri command by validating inputs and delegating to backend
/// services.
pub fn reorder_chapters(
    request: ReorderChaptersRequest,
) -> Result<ReorderChaptersResponse, String> {
    crate::services::document_store::chapter_organization::reorder_chapters(request)
}

/// Renderer requests are guarded even when a legacy in-process caller needs no baseline.
pub mod ipc {
    use super::*;
    use crate::models::document_store_chapter_organization::{ChapterGuard, CheckedChange};
    use crate::services::document_store::chapter_organization::{rename_checked, reorder_checked};
    /// Require a version for the chapter even if its editor tab is closed.
    #[tauri::command]
    pub fn rename_chapter(
        request: RenameChapterRequest,
        guards: Vec<ChapterGuard>,
    ) -> Result<CheckedChange<RenameChapterResponse>, String> {
        rename_checked(request, guards)
    }
    /// Check every affected owner before changing the first row.
    #[tauri::command]
    pub fn reorder_chapters(
        request: ReorderChaptersRequest,
        guards: Vec<ChapterGuard>,
    ) -> Result<CheckedChange<ReorderChaptersResponse>, String> {
        reorder_checked(request, guards)
    }
}
