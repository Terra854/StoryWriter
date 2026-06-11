// Defines serialized Rust models for Document store focus mode. These serde types are part of
// the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Focus Mode Request data across the Document store focus mode backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FocusModeRequest {
    pub project_open: bool,
    pub active_document: bool,
    pub enabled: bool,
    pub sidebar_visible: bool,
    pub context_visible: bool,
    pub context_reveal_mode: bool,
}

/// Carries Focus Mode Response data across the Document store focus mode backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FocusModeResponse {
    pub enabled: bool,
    pub sidebar_visible: bool,
    pub context_visible: bool,
    pub context_reveal_mode: bool,
    pub editor_available: bool,
    pub exit_label: String,
    pub disabled_reason: Option<String>,
}
