// Exposes Project store create a project operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::project_store_create_a_project::{CreateProjectRequest, CreateProjectResponse};

/// Handles the project store create a project Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn project_store_create_a_project(
    request: CreateProjectRequest,
) -> Result<CreateProjectResponse, String> {
    crate::cmd::project::create_project_from_home(request)
}
