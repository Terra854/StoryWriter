//! Compatibility entry points for in-process callers. Desktop dialogs use reviewed commands.
use crate::models::import_export::{
    ExportProjectContentRequest, ExportProjectContentResponse, ImportCleanProjectContentRequest,
    ImportCleanProjectContentResponse,
};

/// Preserve legacy selection semantics while enforcing fresh, exclusive editable packages.
pub fn export_project_content(
    request: ExportProjectContentRequest,
) -> Result<ExportProjectContentResponse, String> {
    super::editable::legacy(request)
}

/// Perform an ordinary file import through the same receipt checks as interactive intake.
pub fn import_clean_project_content(
    request: ImportCleanProjectContentRequest,
) -> Result<ImportCleanProjectContentResponse, String> {
    super::intake::legacy(request)
}
