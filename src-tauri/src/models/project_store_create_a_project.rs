// Defines serialized Rust models for Project store create a project. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::project::Project;

/// Carries Create Project Request data across the Project store create a project backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateProjectRequest {
    pub name: String,
    pub parent_path: String,
}

/// Carries Create Project Response data across the Project store create a project backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProjectResponse {
    pub project: Project,
}
