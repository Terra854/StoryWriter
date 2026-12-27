//! Desktop boundary for verified, manual copies. Directory scans run off the UI thread.
use crate::services::project_store::backup::{
    create_backup, destination, restore_backup, CopySummary,
};
use std::path::{Path, PathBuf};

/// The picker selects an existing parent. Only native code resolves the new child name.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyRequest {
    source: PathBuf,
    destination_parent: PathBuf,
    folder_name: String,
}

/// Keep filesystem operations and their acknowledgement in the same job.
async fn run_copy(
    request: CopyRequest,
    operation: fn(&Path, &Path) -> Result<CopySummary, String>,
) -> Result<CopySummary, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let target = destination(&request.destination_parent, &request.folder_name)?;
        operation(&request.source, &target)
    })
    .await
    .map_err(|_| {
        "The backup operation was interrupted. Check the destination and retry.".to_string()
    })?
}

/// Copy only saved, eligible project files to a new external backup folder.
#[tauri::command]
pub async fn create_project_backup(request: CopyRequest) -> Result<CopySummary, String> {
    run_copy(request, create_backup).await
}

/// Verify the selected backup and publish a separate project without switching workspaces.
#[tauri::command]
pub async fn restore_project_backup(request: CopyRequest) -> Result<CopySummary, String> {
    run_copy(request, restore_backup).await
}
