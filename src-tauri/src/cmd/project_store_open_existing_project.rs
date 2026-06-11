// Exposes Project store open existing project operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::project_store_open_existing_project::{
    OpenExistingProjectRequest, OpenExistingProjectResponse,
};

/// Handles the project store open existing project Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn project_store_open_existing_project(
    request: OpenExistingProjectRequest,
) -> Result<OpenExistingProjectResponse, String> {
    crate::cmd::project::open_existing_project(request)
}
