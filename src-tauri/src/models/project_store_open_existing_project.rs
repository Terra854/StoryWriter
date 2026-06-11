// Defines serialized Rust models for Project store open existing project. These serde types
// are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::project::Project;
use super::project_workspace::ProjectWorkspace;

/// Carries Open Existing Project Request data across the Project store open existing project
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OpenExistingProjectRequest {
    pub root_path: String,
}

/// Carries Open Existing Project Response data across the Project store open existing project
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenExistingProjectResponse {
    pub project: Project,
    pub workspace: ProjectWorkspace,
}
