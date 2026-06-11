// Defines serialized Rust models for Ai harness structured responses. These serde types are
// part of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::structured_response::StructuredResponse;

/// Carries Structured Response Contract data across the Ai harness structured responses
/// backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StructuredResponseContract {
    pub id: String,
    pub workflow: String,
    pub title: String,
    pub required_fields: Vec<String>,
    pub proposed_action_types: Vec<String>,
    pub recovery_strategy: String,
}

/// Carries Structured Response Contract List Result data across the Ai harness structured
/// responses backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StructuredResponseContractListResult {
    pub contracts: Vec<StructuredResponseContract>,
}

/// Carries Structured Response Interpret Request data across the Ai harness structured
/// responses backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StructuredResponseInterpretRequest {
    pub workflow: String,
    pub raw_response: String,
}

/// Carries Structured Response Interpret Result data across the Ai harness structured
/// responses backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StructuredResponseInterpretResult {
    pub response: StructuredResponse,
    pub contract: StructuredResponseContract,
    pub recovered: bool,
    pub recovery_notes: Vec<String>,
    pub raw_response_preserved: bool,
    pub safe_failure: bool,
}

/// Carries Response Recovery Trace data across the Ai harness structured responses backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResponseRecoveryTrace {
    pub workflow: String,
    pub recovered: bool,
    pub safe_failure: bool,
    pub recovery_notes: Vec<String>,
    pub raw_response: String,
}
