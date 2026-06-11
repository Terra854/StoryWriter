// Implements local project-file behavior for Open existing project. This layer preserves
// project Markdown, JSON, and JSONL files as the source of truth.
use crate::models::project::Project;
use crate::models::project_workspace::ProjectWorkspace;

/// Implements the open project operation for Open existing project.
pub fn open_project(root_path: &str) -> Result<(Project, ProjectWorkspace), String> {
    let project = super::project_lifecycle::open_project(root_path)?;
    let workspace = super::project_lifecycle::read_workspace(root_path)?;
    Ok((project, workspace))
}
