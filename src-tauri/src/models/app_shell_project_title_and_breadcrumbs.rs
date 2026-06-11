// Defines serialized Rust models for App shell project title and breadcrumbs. These serde
// types are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Project Title Breadcrumbs data across the App shell project title and breadcrumbs
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectTitleBreadcrumbs {
    pub app_name: String,
    pub project_name: String,
    pub story_name: String,
    pub document_title: String,
}
