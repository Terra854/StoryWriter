// Exposes Import export operations as Tauri commands. Command functions deserialize renderer
// payloads, delegate to services, and return frontend-safe errors.
use crate::models::import_export::{
    ExportProjectContentRequest, ExportProjectContentResponse, ImportCleanProjectContentRequest,
    ImportCleanProjectContentResponse,
};

/// Handles the import export command status Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn import_export_command_status() -> &'static str {
    "import/export commands registered"
}

/// Handles the export project content Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn export_project_content(
    request: ExportProjectContentRequest,
) -> Result<ExportProjectContentResponse, String> {
    crate::services::import_export::project_content::export_project_content(request)
}

/// Handles the import clean project content Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn import_clean_project_content(
    request: ImportCleanProjectContentRequest,
) -> Result<ImportCleanProjectContentResponse, String> {
    crate::services::import_export::project_content::import_clean_project_content(request)
}
