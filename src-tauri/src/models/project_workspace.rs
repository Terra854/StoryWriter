// Defines serialized Rust models for Project workspace. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::entity_link::EntityLink;
use super::manuscript_document::ManuscriptDocument;
use super::story::Story;
use super::timeline::{ProjectCalendar, TimelineEvent};
use super::world_category::WorldCategory;
use super::world_entry::WorldEntry;

/// Carries Project Open Document Tab data across the Project workspace backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectOpenDocumentTab {
    #[serde(default)]
    pub id: String,
    #[serde(default = "default_manuscript_tab_kind")]
    pub kind: String,
    #[serde(default)]
    pub story_id: String,
    #[serde(default)]
    pub document_id: String,
    #[serde(default)]
    pub entry_id: Option<String>,
}

/// Implements the default manuscript tab kind operation for Project workspace.
fn default_manuscript_tab_kind() -> String {
    "manuscript".to_string()
}

/// Carries Project Workspace data across the Project workspace backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectWorkspace {
    pub project_id: String,
    pub project_name: String,
    pub root_path: String,
    /// The native spelling of the canonical path binds guarded writes to the opened location.
    #[serde(default)]
    pub resolved_root: String,
    pub active_story_id: Option<String>,
    pub active_document_id: Option<String>,
    pub active_tab_id: Option<String>,
    pub open_tabs: Vec<ProjectOpenDocumentTab>,
    pub tabs_initialized: bool,
    /// A damaged session can be bypassed without changing the author's documents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_warning: Option<String>,
    pub stories: Vec<Story>,
    pub documents: Vec<ManuscriptDocument>,
    pub world_categories: Vec<WorldCategory>,
    /// Exact category file the author reviewed, including omitted or unknown fields.
    #[serde(default)]
    pub world_categories_version: String,
    pub world_entries: Vec<WorldEntry>,
    pub calendar: ProjectCalendar,
    /// A projected default for a missing calendar has its own absent-file version.
    #[serde(default)]
    pub calendar_version: String,
    pub timeline_events: Vec<TimelineEvent>,
}

/// Carries Project Document Content data across the Project workspace backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectDocumentContent {
    /// Only disk-backed documents carry a save precondition. AI projections omit it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk_version: Option<String>,
    pub story_id: String,
    pub document_id: String,
    pub title: String,
    pub content: String,
    pub word_count: usize,
    pub scene_count: usize,
    pub entity_links: Vec<EntityLink>,
    pub last_saved_at: Option<String>,
}

/// Carries Save Document Request data across the Project workspace backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SaveDocumentRequest {
    pub project_path: String,
    pub story_id: String,
    pub document_id: String,
    pub content: String,
}
