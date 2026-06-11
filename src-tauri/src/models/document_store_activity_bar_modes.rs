// Defines serialized Rust models for Document store activity bar modes. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Activity Bar Modes Request data across the Document store activity bar modes
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActivityBarModesRequest {
    pub project_path: Option<String>,
}

/// Carries Activity Bar Mode View data across the Document store activity bar modes backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActivityBarModeView {
    pub id: String,
    pub title: String,
    pub enabled: bool,
    pub item_count: usize,
    pub message: String,
}

/// Carries Activity Bar Modes Response data across the Document store activity bar modes
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActivityBarModesResponse {
    pub active_mode: String,
    pub modes: Vec<ActivityBarModeView>,
}
