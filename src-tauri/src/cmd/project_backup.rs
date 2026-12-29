//! Desktop boundary for verified manual and scheduled copies. Directory scans run off the UI thread.
use crate::services::project_store::backup::{
    create_reviewed_backup, destination, restore_backup, schedule, CopySummary,
};
use std::path::PathBuf;

/// The picker selects an existing parent. Only native code resolves the new child name.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyRequest {
    source: PathBuf,
    destination_parent: PathBuf,
    folder_name: String,
    project_id: Option<String>,
    resolved_root: Option<PathBuf>,
}

/// Manual, scheduled, restore and cleanup operations share one cross-window lock.
fn storage(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    use tauri::Manager;
    match std::env::var_os("STORYWRITER_APP_DATA_DIR") {
        Some(path) => Ok(PathBuf::from(path)),
        None => app.path().app_local_data_dir().map_err(|_| "Cannot locate local settings.".into()),
    }
}

/// Keep filesystem operations and their acknowledgement in the same job.
async fn run_copy(
    app: tauri::AppHandle,
    request: CopyRequest,
    restore: bool,
) -> Result<CopySummary, String> {
    let storage = storage(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _lock = schedule::operation_lock(&storage)?;
        let target = destination(&request.destination_parent, &request.folder_name)?;
        if restore {
            return restore_backup(&request.source, &target);
        }
        let unavailable = "Reopen the project before creating a backup.";
        create_reviewed_backup(
            &request.source,
            &target,
            request.project_id.as_deref().ok_or(unavailable)?,
            request.resolved_root.as_deref().ok_or(unavailable)?,
        )
    })
    .await
    .map_err(|_| {
        "The backup operation was interrupted. Check the destination and retry.".to_string()
    })?
}

/// Copy only saved, eligible project files to a new external backup folder.
#[tauri::command]
pub async fn create_project_backup(
    app: tauri::AppHandle,
    request: CopyRequest,
) -> Result<CopySummary, String> {
    run_copy(app, request, false).await
}

/// Verify the selected backup and publish a separate project without switching workspaces.
#[tauri::command]
pub async fn restore_project_backup(
    app: tauri::AppHandle,
    request: CopyRequest,
) -> Result<CopySummary, String> {
    run_copy(app, request, true).await
}

/// Only a live workspace checks for due copies. The native clock determines eligibility.
#[tauri::command]
pub async fn project_backup_schedule(
    app: tauri::AppHandle,
    request: schedule::Request,
) -> Result<schedule::Status, String> {
    let storage = storage(&app)?;
    tauri::async_runtime::spawn_blocking(move || schedule::update(&storage, request))
        .await
        .map_err(|_| {
            "The backup check was interrupted. Check the destination and retry.".to_string()
        })?
}
