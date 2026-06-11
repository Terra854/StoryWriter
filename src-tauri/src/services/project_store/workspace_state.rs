// Implements local project-file behavior for Workspace state. This layer preserves project
// Markdown, JSON, and JSONL files as the source of truth.
use serde::{Deserialize, Serialize};

/// Carries Workspace State data across the Workspace state backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct WorkspaceState {
    #[serde(default)]
    pub open_tabs: Vec<WorkspaceStateTab>,
    #[serde(default)]
    pub active_tab_id: Option<String>,
    #[serde(default)]
    pub tabs_initialized: bool,
    #[serde(default)]
    pub last_workspace_mode: Option<String>,
}

/// Carries Workspace State Tab data across the Workspace state backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkspaceStateTab {
    #[serde(default = "default_manuscript_tab_kind")]
    pub kind: String,
    #[serde(default)]
    pub story_id: String,
    #[serde(default)]
    pub document_id: String,
    #[serde(default)]
    pub entry_id: Option<String>,
}

/// Implements the default manuscript tab kind operation for Workspace state.
fn default_manuscript_tab_kind() -> String {
    "manuscript".to_string()
}
