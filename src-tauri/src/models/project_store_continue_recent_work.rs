// Defines serialized Rust models for Project store continue recent work. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::project::RecentProject;
use super::project_workspace::ProjectDocumentContent;

/// Carries Continue Recent Work Request data across the Project store continue recent work
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContinueRecentWorkRequest {
    pub project_path: String,
}

/// Carries Continue Recent Work Response data across the Project store continue recent work
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContinueRecentWorkResponse {
    pub recent_project: RecentProject,
    pub active_document: Option<ProjectDocumentContent>,
}
