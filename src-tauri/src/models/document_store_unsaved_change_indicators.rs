// Defines serialized Rust models for Document store unsaved change indicators. These serde
// types are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Unsaved Change Indicator Request data across the Document store unsaved change
/// indicators backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UnsavedChangeIndicatorRequest {
    pub document_id: Option<String>,
    pub title: String,
    pub dirty: bool,
    pub saving: bool,
    pub word_count: u32,
}

/// Carries Unsaved Change Indicator Response data across the Document store unsaved change
/// indicators backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UnsavedChangeIndicatorResponse {
    pub status: String,
    pub label: String,
    pub tab_badge: Option<String>,
    pub title_suffix: String,
    pub can_save: bool,
    pub aria_label: String,
}
