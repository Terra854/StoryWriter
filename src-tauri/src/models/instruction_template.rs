// Defines serialized Rust models for Instruction template. These serde types are part of the
// JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Instruction Template data across the Instruction template backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstructionTemplate {
    pub id: String,
    pub workflow: String,
    pub version: String,
    pub title: String,
    pub purpose: String,
    pub template_path: String,
    pub expected_response_contract_id: String,
    pub model_notes: Vec<String>,
}
