// Defines serialized Rust models for Safety. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Empty State Request data across the Safety backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EmptyStateRequest {
    pub story_count: usize,
    pub document_count: usize,
    pub world_category_count: usize,
    pub world_entry_count: usize,
    pub revision_count: usize,
    pub model_profile_count: usize,
    pub active_document: bool,
}

/// Carries Empty State Descriptor data across the Safety backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EmptyStateDescriptor {
    pub surface: String,
    pub title: String,
    pub message: String,
    pub action_label: Option<String>,
}

/// Carries Empty State Response data across the Safety backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EmptyStateResponse {
    pub states: Vec<EmptyStateDescriptor>,
}

/// Carries Recoverable Error Request data across the Safety backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecoverableErrorRequest {
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub surface: Option<String>,
}

/// Carries Recoverable Error Response data across the Safety backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecoverableErrorResponse {
    pub code: String,
    pub message: String,
    pub recovery: Vec<String>,
    pub severity: String,
}

/// Carries Destructive Action Confirmation Request data across the Safety backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DestructiveActionConfirmationRequest {
    pub action_type: String,
    pub label: String,
    #[serde(default)]
    pub dirty: bool,
    #[serde(default)]
    pub child_count: usize,
}

/// Carries Destructive Action Confirmation Response data across the Safety backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DestructiveActionConfirmationResponse {
    pub required: bool,
    pub title: String,
    pub message: String,
    pub confirm_label: String,
    pub cancel_label: String,
}
