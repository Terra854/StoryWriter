// Defines serialized Rust models for Document store save and save all. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use crate::models::project_workspace::ProjectDocumentContent;

/// Carries Save All Document Input data across the Document store save and save all backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SaveAllDocumentInput {
    pub story_id: String,
    pub document_id: String,
    pub title: Option<String>,
    pub content: String,
}

/// Carries Save All Documents Request data across the Document store save and save all backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SaveAllDocumentsRequest {
    pub project_path: String,
    pub documents: Vec<SaveAllDocumentInput>,
}

/// Carries Save All Documents Response data across the Document store save and save all
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SaveAllDocumentsResponse {
    pub saved_documents: Vec<ProjectDocumentContent>,
    pub saved_count: usize,
}

/// Save All uses positional preconditions in the same order as the submitted documents.
pub type SaveAllGuards = Vec<super::document_store_edit_manuscript_text::SaveGuard>;
