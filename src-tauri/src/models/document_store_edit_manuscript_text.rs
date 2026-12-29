// Defines serialized Rust models for Document store edit manuscript text. These serde types
// are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::project_workspace::ProjectDocumentContent;

/// Carries Edit Manuscript Text Request data across the Document store edit manuscript text
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EditManuscriptTextRequest {
    pub project_path: String,
    pub story_id: String,
    pub document_id: String,
    pub title: Option<String>,
    pub content: String,
    pub revision_source: Option<String>,
    pub revision_summary: Option<String>,
}

/// Carries Edit Manuscript Text Response data across the Document store edit manuscript text
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EditManuscriptTextResponse {
    pub active_document: ProjectDocumentContent,
}

/// Sibling command argument keeps older Rust request literals and offline fixtures readable.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SaveGuard {
    /// The project UUID seen when this editor opened the source.
    pub expected_project_id: Option<String>,
    /// Resolved physical directory returned with the original workspace.
    pub expected_root: Option<String>,
    pub expected_disk_version: Option<String>,
    pub revision_source: Option<String>,
    pub revision_summary: Option<String>,
}
