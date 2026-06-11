// Defines serialized Rust models for Context. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Context Item data across the Context backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextItem {
    pub item_type: String,
    pub id: String,
    pub title: String,
    pub content: String,
    pub reason: String,
    pub priority: i32,
}

/// Carries Context Assembly Plan data across the Context backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextAssemblyPlan {
    pub id: String,
    pub workflow: String,
    pub included: Vec<ContextItem>,
    pub excluded: Vec<ContextItem>,
    pub truncated: Vec<ContextItem>,
    pub estimated_input_tokens: usize,
    pub limit: usize,
}
