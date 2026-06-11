// Defines serialized Rust models for Document tab. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Document Tab data across the Document tab backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DocumentTab {
    pub id: String,
    pub target_type: String,
    pub target_id: String,
    pub active: bool,
    pub dirty: bool,
    pub cursor_position: usize,
    pub selection_start: Option<usize>,
    pub selection_end: Option<usize>,
    pub opened_at: String,
}
