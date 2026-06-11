// Implements local project-file behavior for Manage recent projects. This layer preserves
// project Markdown, JSON, and JSONL files as the source of truth.
use std::path::Path;

use crate::models::project_store_manage_recent_projects::{
    ManageRecentProjectsRequest, ManageRecentProjectsResponse, RemoveRecentProjectRequest,
    RemoveRecentProjectResponse,
};

use super::recent_projects;

/// Implements the manage recent projects operation for Manage recent projects.
pub fn manage_recent_projects(
    app_data_dir: impl AsRef<Path>,
    request: ManageRecentProjectsRequest,
) -> Result<ManageRecentProjectsResponse, String> {
    let mut recent_projects = recent_projects::list_recent_projects(app_data_dir)?;
    let missing_count = recent_projects.iter().filter(|project| project.missing).count();
    if !request.include_missing {
        recent_projects.retain(|project| !project.missing);
    }

    Ok(ManageRecentProjectsResponse {
        visible_count: recent_projects.len(),
        recent_projects,
        missing_count,
        max_recent_count: recent_projects::MAX_RECENT_PROJECTS,
    })
}

/// Implements the remove recent project entry operation for Manage recent projects.
pub fn remove_recent_project_entry(
    app_data_dir: impl AsRef<Path>,
    request: RemoveRecentProjectRequest,
) -> Result<RemoveRecentProjectResponse, String> {
    let project_files_preserved = Path::new(&request.root_path).exists();
    let recent_projects = recent_projects::remove_recent_project(app_data_dir, &request.root_path)?;

    Ok(RemoveRecentProjectResponse {
        recent_projects,
        removed_root_path: request.root_path,
        project_files_preserved,
    })
}
