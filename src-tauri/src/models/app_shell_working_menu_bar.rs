// Defines serialized Rust models for App shell working menu bar. These serde types are part of
// the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Working Menu Bar Request data across the App shell working menu bar backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkingMenuBarRequest {
    pub project_open: bool,
    pub active_document: bool,
    pub ai_configured: bool,
    pub unsaved_changes: bool,
}

/// Carries Working Menu Command Status data across the App shell working menu bar backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkingMenuCommandStatus {
    pub menu: String,
    pub action: String,
    pub label: String,
    pub enabled: bool,
    pub disabled_reason: Option<String>,
}

/// Carries Working Menu Bar Status data across the App shell working menu bar backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkingMenuBarStatus {
    pub commands: Vec<WorkingMenuCommandStatus>,
}
