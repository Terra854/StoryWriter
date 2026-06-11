// Defines serialized Rust models for Ai harness context selection transparency. These serde
// types are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::context::ContextAssemblyPlan;

/// Carries Context Selection Transparency Request data across the Ai harness context selection
/// transparency backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextSelectionTransparencyRequest {
    pub context_plan: ContextAssemblyPlan,
}

/// Carries Context Selection Transparency Response data across the Ai harness context
/// selection transparency backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextSelectionTransparencyResponse {
    pub summary: String,
    pub included_count: usize,
    pub truncated_count: usize,
    pub excluded_count: usize,
    pub context_plan: ContextAssemblyPlan,
}
