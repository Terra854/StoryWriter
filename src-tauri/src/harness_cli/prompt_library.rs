// Defines Rust backend wiring for Prompt library.
use crate::models::stress_runner_prompt_library::{
    PromptLibraryReport, PromptLibraryReportRequest,
};

/// Implements the export prompt library report cli operation for Prompt library.
pub fn export_prompt_library_report_cli(
    request: PromptLibraryReportRequest,
) -> Result<PromptLibraryReport, String> {
    crate::services::stress_runner::prompt_library::export_prompt_library_report(request)
}
