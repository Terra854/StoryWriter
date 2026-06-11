// Defines serialized Rust models for Stress runner prompt library. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::ai_harness_structured_responses::StructuredResponseContract;

/// Carries Prompt Library List Request data across the Stress runner prompt library backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PromptLibraryListRequest {
    #[serde(default)]
    pub workflow: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub include_body: bool,
}

/// Carries Prompt Library Template Summary data across the Stress runner prompt library
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PromptLibraryTemplateSummary {
    pub id: String,
    pub workflow: String,
    pub version: String,
    pub title: String,
    pub purpose: String,
    pub template_path: String,
    pub expected_response_contract_id: String,
    pub category: String,
    pub model_notes: Vec<String>,
    #[serde(default)]
    pub body_preview: Option<String>,
}

/// Carries Prompt Library List Result data across the Stress runner prompt library backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PromptLibraryListResult {
    pub templates: Vec<PromptLibraryTemplateSummary>,
}

/// Carries Prompt Library Template Request data across the Stress runner prompt library
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PromptLibraryTemplateRequest {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub workflow: Option<String>,
}

/// Carries Prompt Library Template Detail data across the Stress runner prompt library backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PromptLibraryTemplateDetail {
    pub template: PromptLibraryTemplateSummary,
    pub system_prompt: String,
    pub response_contract: StructuredResponseContract,
}

/// Carries Prompt Library Validation Issue data across the Stress runner prompt library
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PromptLibraryValidationIssue {
    pub severity: String,
    pub template_id: String,
    pub message: String,
}

/// Carries Prompt Library Report Request data across the Stress runner prompt library backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PromptLibraryReportRequest {
    #[serde(default)]
    pub output_dir: String,
    #[serde(default)]
    pub include_body: bool,
}

/// Carries Prompt Library Report data across the Stress runner prompt library backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PromptLibraryReport {
    pub status: String,
    pub template_count: usize,
    pub categories: Vec<String>,
    pub templates: Vec<PromptLibraryTemplateSummary>,
    pub validation_issues: Vec<PromptLibraryValidationIssue>,
    #[serde(default)]
    pub report_path: Option<String>,
    pub warnings: Vec<String>,
}
