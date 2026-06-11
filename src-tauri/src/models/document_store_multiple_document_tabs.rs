// Defines serialized Rust models for Document store multiple document tabs. These serde types
// are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::project_workspace::ProjectDocumentContent;

/// Carries Multiple Document Tabs Request data across the Document store multiple document
/// tabs backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MultipleDocumentTabsRequest {
    pub project_path: String,
    pub story_id: String,
    pub document_id: String,
}

/// Carries Document Tab View data across the Document store multiple document tabs backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DocumentTabView {
    pub id: String,
    pub story_id: String,
    pub document_id: String,
    pub title: String,
    pub dirty: bool,
    pub active: bool,
    pub word_count: usize,
    pub scene_count: usize,
    pub last_saved_at: Option<String>,
}

/// Carries Multiple Document Tabs Response data across the Document store multiple document
/// tabs backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MultipleDocumentTabsResponse {
    pub active_document: ProjectDocumentContent,
    pub open_tabs: Vec<DocumentTabView>,
    pub active_tab_id: String,
}
