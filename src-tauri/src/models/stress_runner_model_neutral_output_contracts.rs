// Defines serialized Rust models for Stress runner model neutral output contracts. These serde
// types are part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::ai_harness_structured_responses::StructuredResponseContract;

/// Carries Model Neutral Output Contract List Request data across the Stress runner model
/// neutral output contracts backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelNeutralOutputContractListRequest {
    pub workflow: Option<String>,
    pub include_examples: bool,
}

/// Carries Model Neutral Output Contract List Result data across the Stress runner model
/// neutral output contracts backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelNeutralOutputContractListResult {
    pub contracts: Vec<ModelNeutralOutputContractSummary>,
}

/// Carries Model Neutral Output Contract Request data across the Stress runner model neutral
/// output contracts backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelNeutralOutputContractRequest {
    pub id: Option<String>,
    pub workflow: Option<String>,
}

/// Carries Model Neutral Output Contract Summary data across the Stress runner model neutral
/// output contracts backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelNeutralOutputContractSummary {
    pub id: String,
    pub workflow: String,
    pub title: String,
    pub required_fields: Vec<String>,
    pub proposed_action_types: Vec<String>,
    pub recovery_strategy: String,
    pub response_modes: Vec<String>,
    pub prompt_template_ids: Vec<String>,
    pub examples: Vec<ModelNeutralOutputExample>,
}

/// Carries Model Neutral Output Contract Detail data across the Stress runner model neutral
/// output contracts backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelNeutralOutputContractDetail {
    pub contract: ModelNeutralOutputContractSummary,
    pub interpretations: Vec<ModelNeutralOutputInterpretation>,
}

/// Carries Model Neutral Output Example data across the Stress runner model neutral output
/// contracts backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelNeutralOutputExample {
    pub label: String,
    pub workflow: String,
    pub raw_response: String,
    pub expected_status: String,
    pub expected_safe_failure: bool,
}

/// Carries Model Neutral Output Interpretation data across the Stress runner model neutral
/// output contracts backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelNeutralOutputInterpretation {
    pub label: String,
    pub workflow: String,
    pub contract_id: String,
    pub status: String,
    pub recovered: bool,
    pub safe_failure: bool,
    pub proposed_action_count: usize,
    pub metadata_keys: Vec<String>,
    pub recovery_notes: Vec<String>,
    pub user_visible_text: String,
}

/// Carries Model Neutral Output Contract Report Request data across the Stress runner model
/// neutral output contracts backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelNeutralOutputContractReportRequest {
    pub output_dir: String,
    pub include_examples: bool,
}

/// Carries Model Neutral Output Contract Validation Issue data across the Stress runner model
/// neutral output contracts backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelNeutralOutputContractValidationIssue {
    pub severity: String,
    pub workflow: String,
    pub message: String,
}

/// Carries Model Neutral Output Contract Report data across the Stress runner model neutral
/// output contracts backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelNeutralOutputContractReport {
    pub status: String,
    pub contract_count: usize,
    pub workflow_count: usize,
    pub contracts: Vec<ModelNeutralOutputContractSummary>,
    pub interpretations: Vec<ModelNeutralOutputInterpretation>,
    pub validation_issues: Vec<ModelNeutralOutputContractValidationIssue>,
    pub report_path: Option<String>,
    pub warnings: Vec<String>,
}

/// Converts structured-response contracts into model-neutral report rows.
impl From<StructuredResponseContract> for ModelNeutralOutputContractSummary {
    /// Copies the contract metadata needed by the output-contract report.
    fn from(contract: StructuredResponseContract) -> Self {
        Self {
            id: contract.id,
            workflow: contract.workflow,
            title: contract.title,
            required_fields: contract.required_fields,
            proposed_action_types: contract.proposed_action_types,
            recovery_strategy: contract.recovery_strategy,
            response_modes: Vec::new(),
            prompt_template_ids: Vec::new(),
            examples: Vec::new(),
        }
    }
}
