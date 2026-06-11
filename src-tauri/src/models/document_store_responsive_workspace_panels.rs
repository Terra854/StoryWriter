// Defines serialized Rust models for Document store responsive workspace panels. These serde
// types are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Responsive Workspace Panels Request data across the Document store responsive
/// workspace panels backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ResponsiveWorkspacePanelsRequest {
    pub viewport_width: Option<u32>,
    pub mode: Option<String>,
    pub project_open: bool,
    pub focus_mode: bool,
    pub sidebar_visible: bool,
    pub context_visible: bool,
    pub context_reveal_mode: bool,
    pub preferred_panel: Option<String>,
}

/// Carries Responsive Workspace Panels Response data across the Document store responsive
/// workspace panels backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ResponsiveWorkspacePanelsResponse {
    pub mode: String,
    pub allow_both_panels: bool,
    pub sidebar_visible: bool,
    pub context_visible: bool,
    pub context_reveal_mode: bool,
    pub right_panel_reachable: bool,
    pub body_class_name: String,
    pub disabled_reason: Option<String>,
}
