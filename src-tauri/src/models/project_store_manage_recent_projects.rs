// Defines serialized Rust models for Project store manage recent projects. These serde types
// are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::project::RecentProject;

/// Carries Manage Recent Projects Request data across the Project store manage recent projects
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ManageRecentProjectsRequest {
    #[serde(default)]
    pub include_missing: bool,
}

/// Carries Manage Recent Projects Response data across the Project store manage recent
/// projects backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ManageRecentProjectsResponse {
    pub recent_projects: Vec<RecentProject>,
    pub visible_count: usize,
    pub missing_count: usize,
    pub max_recent_count: usize,
}

/// Carries Remove Recent Project Request data across the Project store manage recent projects
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RemoveRecentProjectRequest {
    pub root_path: String,
}

/// Carries Remove Recent Project Response data across the Project store manage recent projects
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RemoveRecentProjectResponse {
    pub recent_projects: Vec<RecentProject>,
    pub removed_root_path: String,
    pub project_files_preserved: bool,
}
