// Exposes Project store continue recent work operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::project_store_continue_recent_work::{
    ContinueRecentWorkRequest, ContinueRecentWorkResponse,
};

/// Handles the project store continue recent work Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn project_store_continue_recent_work(
    request: ContinueRecentWorkRequest,
) -> Result<ContinueRecentWorkResponse, String> {
    let recent_projects =
        crate::services::project_store::recent_projects::remember_project_from_root(
            crate::services::project_store::recent_projects::default_app_data_dir()?,
            &request.project_path,
        )?;
    let recent_project = recent_projects
        .into_iter()
        .find(|project| project.root_path == request.project_path)
        .ok_or_else(|| "Recent project could not be recorded".to_string())?;
    let active_document = crate::services::project_store::project_lifecycle::read_active_document(
        request.project_path,
    )?;

    Ok(ContinueRecentWorkResponse { recent_project, active_document })
}
