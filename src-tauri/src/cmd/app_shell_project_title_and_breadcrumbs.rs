// Exposes App shell project title and breadcrumbs operations as Tauri commands. Command
// functions deserialize renderer payloads, delegate to services, and return frontend-safe
// errors.
use crate::models::app_shell_project_title_and_breadcrumbs::ProjectTitleBreadcrumbs;

/// Handles the project title breadcrumbs Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn project_title_breadcrumbs(project_path: String) -> Result<ProjectTitleBreadcrumbs, String> {
    crate::services::app_shell::project_title::title_breadcrumbs(&project_path)
}
