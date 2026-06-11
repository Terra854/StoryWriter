// Defines serialized Rust models for Project store start from home. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::project::RecentProject;

/// Carries Start From Home Request data across the Project store start from home backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StartFromHomeRequest {
    pub include_missing: bool,
}

/// Carries Start From Home Response data across the Project store start from home backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StartFromHomeResponse {
    pub recent_projects: Vec<RecentProject>,
    pub can_create_project: bool,
    pub can_open_project: bool,
}
