// Exposes Document store project tree navigation operations as Tauri commands. Command
// functions deserialize renderer payloads, delegate to services, and return frontend-safe
// errors.
use crate::models::document_store_project_tree_navigation::{
    ProjectTreeNavigationRequest, ProjectTreeNavigationResponse,
};

/// Handles the project tree navigation Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn project_tree_navigation(
    request: ProjectTreeNavigationRequest,
) -> Result<ProjectTreeNavigationResponse, String> {
    crate::services::document_store::project_tree_navigation::project_tree_navigation(request)
}
