// Defines serialized Rust models for App shell keyboard shortcuts. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Keyboard Shortcuts Request data across the App shell keyboard shortcuts backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KeyboardShortcutsRequest {
    #[serde(default)]
    pub platform: Option<String>,
    #[serde(default)]
    pub project_open: bool,
    #[serde(default)]
    pub active_document: bool,
    #[serde(default)]
    pub ai_configured: bool,
    #[serde(default)]
    pub unsaved_changes: bool,
    #[serde(default)]
    pub alternate_document_count: usize,
    #[serde(default)]
    pub open_document_count: usize,
}

/// Carries Keyboard Shortcut Status data across the App shell keyboard shortcuts backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KeyboardShortcutStatus {
    pub id: String,
    pub command_id: String,
    pub action: String,
    pub title: String,
    pub shortcut: String,
    pub enabled: bool,
    pub disabled_reason: Option<String>,
}

/// Carries Keyboard Shortcuts Response data across the App shell keyboard shortcuts backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KeyboardShortcutsResponse {
    pub platform: String,
    pub shortcuts: Vec<KeyboardShortcutStatus>,
}
