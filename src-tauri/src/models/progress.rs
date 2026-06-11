// Defines serialized Rust models for Progress. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Progress Event data across the Progress backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProgressEvent {
    pub trace_id: String,
    pub phase: String,
    pub message: String,
    pub completed: Option<u64>,
    pub total: Option<u64>,
    pub cancelable: bool,
}
