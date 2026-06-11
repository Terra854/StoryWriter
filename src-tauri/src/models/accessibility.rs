// Defines serialized Rust models for Accessibility. These serde types are part of the JSON
// boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Accessibility Check data across the Accessibility backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AccessibilityCheck {
    pub id: String,
    pub workflow: String,
    pub label: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery: Option<String>,
}

/// Carries Accessibility Basics Response data across the Accessibility backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AccessibilityBasicsResponse {
    pub checks: Vec<AccessibilityCheck>,
    pub pass_count: usize,
    pub warning_count: usize,
    pub fail_count: usize,
    pub ready: bool,
}
