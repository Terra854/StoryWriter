// Implements local project-file behavior for Create a project. This layer preserves project
// Markdown, JSON, and JSONL files as the source of truth.
use crate::models::project::Project;

/// Implements the create project operation for Create a project.
pub fn create_project(parent_path: &str, name: &str) -> Result<Project, String> {
    super::project_lifecycle::create_project(parent_path, name)
}
