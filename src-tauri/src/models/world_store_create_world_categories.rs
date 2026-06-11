// Defines serialized Rust models for World store create world categories. These serde types
// are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::project_workspace::ProjectWorkspace;
use super::world_category::WorldCategory;

/// Carries Create World Category Request data across the World store create world categories
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateWorldCategoryRequest {
    pub project_path: String,
    pub name: String,
    pub plural_name: Option<String>,
    pub icon_key: String,
    pub accent_color: String,
}

/// Carries Save World Categories Request data across the World store create world categories
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SaveWorldCategoriesRequest {
    pub project_path: String,
    pub categories: Vec<WorldCategoryInput>,
}

/// Carries World Category Input data across the World store create world categories backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorldCategoryInput {
    pub id: Option<String>,
    pub name: String,
    pub plural_name: String,
    pub icon_key: String,
    pub accent_color: String,
    pub default_open: Option<bool>,
}

/// Carries World Category Response data across the World store create world categories backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorldCategoryResponse {
    pub category: WorldCategory,
    pub workspace: ProjectWorkspace,
}

/// Carries World Categories Response data across the World store create world categories
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorldCategoriesResponse {
    pub categories: Vec<WorldCategory>,
    pub workspace: ProjectWorkspace,
}
