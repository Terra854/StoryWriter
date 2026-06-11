// Exposes Ai harness response recovery operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::ai_harness_structured_responses::{
    StructuredResponseInterpretRequest, StructuredResponseInterpretResult,
};
use crate::services::ai_harness::response_recovery;

/// Handles the recover malformed response Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn recover_malformed_response(
    request: StructuredResponseInterpretRequest,
) -> Result<StructuredResponseInterpretResult, String> {
    response_recovery::recover_malformed_response(request)
}
