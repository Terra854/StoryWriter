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
    use crate::services::document_store::chapter_organization::{rename_bound, reorder_bound};
    use crate::services::project_store::{
        atomic_write::SaveTransaction, project_lifecycle::read_document_locked,
    };
    use std::path::{Path, PathBuf};

    /// Closed chapters need a snapshot too. Never trigger unbound journal recovery
    /// while collecting baselines for a rename or permutation from an older window.
    #[tauri::command]
    pub async fn chapter_review_version(
        path: String,
        project_id: String,
        resolved_root: PathBuf,
        story_id: String,
        document_id: String,
    ) -> Result<String, String> {
        crate::cmd::project::project_io(move || {
            let root = Path::new(&path);
            let _lock = SaveTransaction::begin_review(root, &project_id, &resolved_root)?;
            let doc = read_document_locked(root, &story_id, &document_id)?;
            if doc.story_id != story_id || doc.document_id != document_id {
                return Err("Unexpected chapter identity.".into());
            }
            doc.disk_version.ok_or_else(|| "Reopen the chapter to check its version.".into())
        })
        .await
    }

    /// Require a version for the chapter even if its editor tab is closed.
    #[tauri::command]
    pub fn rename_chapter(
        request: RenameChapterRequest,
        guards: Vec<ChapterGuard>,
        project_id: String,
        resolved_root: PathBuf,
    ) -> Result<CheckedChange<RenameChapterResponse>, String> {
        rename_bound(request, guards, &project_id, &resolved_root)
    }
    /// Check every affected owner before changing the first row.
    #[tauri::command]
    pub fn reorder_chapters(
        request: ReorderChaptersRequest,
        guards: Vec<ChapterGuard>,
        project_id: String,
        resolved_root: PathBuf,
    ) -> Result<CheckedChange<ReorderChaptersResponse>, String> {
        reorder_bound(request, guards, &project_id, &resolved_root)
    }
}
