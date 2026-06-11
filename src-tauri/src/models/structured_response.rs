// Defines serialized Rust models for Structured response. These serde types are part of the
// JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Carries Structured Response data across the Structured response backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StructuredResponse {
    pub workflow: String,
    pub status: String,
    pub user_visible_text: String,
    pub proposed_actions: Vec<Value>,
    pub metadata: Value,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}
