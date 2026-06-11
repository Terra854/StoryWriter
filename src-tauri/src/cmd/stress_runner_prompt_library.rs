// Exposes Stress runner prompt library operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::stress_runner_prompt_library::{
    PromptLibraryListRequest, PromptLibraryListResult, PromptLibraryReport,
    PromptLibraryReportRequest, PromptLibraryTemplateDetail, PromptLibraryTemplateRequest,
};

/// Handles the list prompt library templates Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn list_prompt_library_templates(request: PromptLibraryListRequest) -> PromptLibraryListResult {
    crate::services::stress_runner::prompt_library::list_prompt_library_templates(request)
}

/// Handles the get prompt library template Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn get_prompt_library_template(
    request: PromptLibraryTemplateRequest,
) -> Result<PromptLibraryTemplateDetail, String> {
    crate::services::stress_runner::prompt_library::get_prompt_library_template(request)
}

/// Handles the export prompt library report Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn export_prompt_library_report(
    request: PromptLibraryReportRequest,
) -> Result<PromptLibraryReport, String> {
    crate::services::stress_runner::prompt_library::export_prompt_library_report(request)
}
