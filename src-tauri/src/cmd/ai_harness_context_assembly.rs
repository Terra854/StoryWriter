// Exposes Ai harness context assembly operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::ai_harness_context_assembly::{ContextAssemblyRequest, ContextAssemblyResponse};

/// Handles the assemble context from worldbuilding Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn assemble_context_from_worldbuilding(
    request: ContextAssemblyRequest,
) -> Result<ContextAssemblyResponse, String> {
    crate::services::ai_harness::context_assembly::assemble_context_from_worldbuilding(request)
}
