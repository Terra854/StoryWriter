// Defines serialized Rust models for Ai harness instruction packs. These serde types are part
// of the JSON boundary between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

use super::ai_harness_structured_responses::StructuredResponseContract;
use super::instruction_template::InstructionTemplate;

/// Carries Instruction Pack List Result data across the Ai harness instruction packs backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstructionPackListResult {
    pub templates: Vec<InstructionTemplate>,
}

/// Carries Instruction Pack Request data across the Ai harness instruction packs backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstructionPackRequest {
    pub workflow: String,
}

/// Carries Instruction Pack Detail data across the Ai harness instruction packs backend
/// boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstructionPackDetail {
    pub template: InstructionTemplate,
    pub system_prompt: String,
    pub response_contract: StructuredResponseContract,
}
