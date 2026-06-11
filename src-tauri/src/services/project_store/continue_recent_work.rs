// Implements local project-file behavior for Continue recent work. This layer preserves
// project Markdown, JSON, and JSONL files as the source of truth.
use crate::models::project_workspace::ProjectDocumentContent;

/// Implements the active document operation for Continue recent work.
pub fn active_document(root_path: &str) -> Result<Option<ProjectDocumentContent>, String> {
    super::project_lifecycle::read_active_document(root_path)
}
