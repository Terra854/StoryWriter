// Defines serialized Rust models for World category. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries World Category data across the World category backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorldCategory {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub plural_name: String,
    pub icon_key: String,
    pub accent_color: String,
    pub display_order: i32,
    pub default_open: bool,
}
