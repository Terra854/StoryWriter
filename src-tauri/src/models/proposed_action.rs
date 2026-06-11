// Defines serialized Rust models for Proposed action. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Carries Proposed Action data across the Proposed action backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProposedAction {
    pub id: String,
    pub action_type: String,
    pub target_id: Option<String>,
    pub payload: Value,
    pub status: String,
    pub created_at: String,
}
