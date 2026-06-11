// Exposes Ai harness structured responses operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::ai_harness_structured_responses::{
    StructuredResponseContractListResult, StructuredResponseInterpretRequest,
    StructuredResponseInterpretResult,
};
use crate::services::ai_harness::{response_recovery, structured_responses};

/// Handles the list structured response contracts Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn list_structured_response_contracts() -> StructuredResponseContractListResult {
    structured_responses::list_structured_response_contracts()
}

/// Handles the interpret structured response Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn interpret_structured_response(
    request: StructuredResponseInterpretRequest,
) -> Result<StructuredResponseInterpretResult, String> {
    response_recovery::interpret_structured_response(request)
}
