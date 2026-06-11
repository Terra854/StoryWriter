// Defines serialized Rust models for Stress runner tool action parsing. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Carries Tool Action Parse Request data across the Stress runner tool action parsing backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ToolActionParseRequest {
    pub workflow: String,
    pub raw_response: String,
    pub include_raw_actions: bool,
}

/// Carries Tool Action Parse Result data across the Stress runner tool action parsing backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolActionParseResult {
    pub workflow: String,
    pub contract_id: String,
    pub status: String,
    pub user_visible_text: String,
    pub recovered: bool,
    pub safe_failure: bool,
    pub action_count: usize,
    pub valid_action_count: usize,
    pub invalid_action_count: usize,
    pub unsupported_action_count: usize,
    pub actions: Vec<ParsedToolAction>,
    pub warnings: Vec<String>,
    pub recovery_notes: Vec<String>,
    pub errors: Vec<String>,
}

/// Carries Parsed Tool Action data across the Stress runner tool action parsing backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ParsedToolAction {
    pub index: usize,
    pub action_type: String,
    pub source_action_type: String,
    pub status: String,
    pub review_required: bool,
    pub payload: Value,
    pub raw_action: Option<Value>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

/// Carries Tool Action Parsing Report Request data across the Stress runner tool action
/// parsing backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ToolActionParsingReportRequest {
    pub output_dir: String,
    pub include_samples: bool,
}

/// Carries Tool Action Parsing Report data across the Stress runner tool action parsing
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolActionParsingReport {
    pub status: String,
    pub sample_count: usize,
    pub parsed_samples: Vec<ToolActionParseResult>,
    pub validation_issues: Vec<ToolActionParsingValidationIssue>,
    pub report_path: Option<String>,
    pub warnings: Vec<String>,
}

/// Carries Tool Action Parsing Validation Issue data across the Stress runner tool action
/// parsing backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ToolActionParsingValidationIssue {
    pub severity: String,
    pub workflow: String,
    pub message: String,
}
