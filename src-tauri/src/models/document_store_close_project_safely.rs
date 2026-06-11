// Defines serialized Rust models for Document store close project safely. These serde types
// are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Close Project Safety Request data across the Document store close project safely
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CloseProjectSafetyRequest {
    pub dirty_document_count: usize,
}

/// Carries Close Project Safety Response data across the Document store close project safely
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CloseProjectSafetyResponse {
    pub can_close_immediately: bool,
    pub requires_decision: bool,
    pub dirty_document_count: usize,
    pub message: String,
    pub available_actions: Vec<String>,
}
