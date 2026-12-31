//! Read only verified scene summaries when the private planning workspace opens.
use crate::services::{project_store::atomic_write::read_consistent_bound, storyboard};
use std::path::Path;

/// Nothing in this view assigns an identity or opens a chapter in the editor.
#[tauri::command]
pub async fn read_storyboard(
    path: String,
    project: String,
    resolved_root: String,
    story: String,
) -> Result<storyboard::BoardData, String> {
    super::project::project_io(move || {
        let root = Path::new(&path);
        read_consistent_bound(root, &project, Path::new(&resolved_root), || {
            storyboard::read_locked(root, &project, &story)
        })
    })
    .await
}
