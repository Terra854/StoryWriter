// Defines serialized Rust models for Context budget awareness. These serde types are part of
// the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::context::ContextAssemblyPlan;
use super::context_pin_context_entries::ContextEntryCandidate;

/// Carries Context Budget Document data across the Context budget awareness backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextBudgetDocument {
    pub story_id: String,
    pub document_id: String,
    pub title: String,
    pub content: String,
}

/// Carries Context Budget Awareness Request data across the Context budget awareness backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextBudgetAwarenessRequest {
    pub project_path: String,
    #[serde(default)]
    pub workflow: Option<String>,
    #[serde(default)]
    pub active_document: Option<ContextBudgetDocument>,
    #[serde(default)]
    pub context_candidates: Vec<ContextEntryCandidate>,
    #[serde(default)]
    pub context_limit: Option<usize>,
}

/// Carries Context Budget Summary data across the Context budget awareness backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContextBudgetSummary {
    pub included_count: usize,
    pub excluded_count: usize,
    pub truncated_count: usize,
    pub estimated_input_tokens: usize,
    pub limit: usize,
    pub usage_ratio: f64,
    pub severity: String,
    pub message: String,
}

/// Carries Context Budget Awareness Response data across the Context budget awareness backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContextBudgetAwarenessResponse {
    pub summary: ContextBudgetSummary,
    pub context_plan: ContextAssemblyPlan,
    pub warnings: Vec<String>,
}
