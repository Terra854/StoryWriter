//! Desktop access to project-local deleted work. Never accept a payload path from the UI.
use crate::models::project_workspace::ProjectWorkspace;
use crate::services::document_store::trash::{self, DeletedItem};
use std::path::Path;

/// Return restorable items in descending order of deletion.
#[tauri::command]
pub fn list_deleted_work(project_path: String) -> Result<Vec<DeletedItem>, String> {
    trash::list(Path::new(&project_path))
}

/// Restore a verified archive identified by its opaque ID, preserving current open tabs.
#[tauri::command]
pub fn restore_deleted_work(
    project_path: String,
    item_id: String,
) -> Result<ProjectWorkspace, String> {
    trash::restore(Path::new(&project_path), &item_id)
}
