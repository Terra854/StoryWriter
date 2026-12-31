// Exposes Project store manage recent projects operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::project_store_manage_recent_projects::{
    ManageRecentProjectsRequest, ManageRecentProjectsResponse, RemoveRecentProjectRequest,
    RemoveRecentProjectResponse,
};
use crate::services::project_store::manage_recent_projects::{
    manage_recent_projects as manage_recent_projects_service,
    remove_recent_project_entry as remove_recent_project_entry_service,
};
use crate::services::project_store::recent_projects::default_app_data_dir;

/// Handles the manage recent projects Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn manage_recent_projects(
    request: ManageRecentProjectsRequest,
) -> Result<ManageRecentProjectsResponse, String> {
    manage_recent_projects_service(default_app_data_dir()?, request)
}

/// Handles the remove recent project entry Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn remove_recent_project_entry(
    request: RemoveRecentProjectRequest,
) -> Result<RemoveRecentProjectResponse, String> {
    remove_recent_project_entry_service(default_app_data_dir()?, request)
}
