// Defines serialized Rust models for App shell command palette. These serde types are part of
// the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Command Palette Request data across the App shell command palette backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommandPaletteRequest {
    pub query: String,
    pub project_open: bool,
    pub active_document: bool,
    pub ai_configured: bool,
    pub unsaved_changes: bool,
}

/// Carries Command Palette Item data across the App shell command palette backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommandPaletteItem {
    pub id: String,
    pub group: String,
    pub title: String,
    pub action: String,
    pub shortcut: Option<String>,
    pub enabled: bool,
    pub disabled_reason: Option<String>,
}

/// Carries Command Palette Response data across the App shell command palette backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommandPaletteResponse {
    pub items: Vec<CommandPaletteItem>,
}
