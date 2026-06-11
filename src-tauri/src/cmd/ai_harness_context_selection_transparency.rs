// Exposes Ai harness context selection transparency operations as Tauri commands. Command
// functions deserialize renderer payloads, delegate to services, and return frontend-safe
// errors.
use crate::models::ai_harness_context_selection_transparency::{
    ContextSelectionTransparencyRequest, ContextSelectionTransparencyResponse,
};

/// Handles the summarize context selection Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn summarize_context_selection(
    request: ContextSelectionTransparencyRequest,
) -> ContextSelectionTransparencyResponse {
    crate::services::ai_harness::context_selection_transparency::summarize_context_selection(
        request,
    )
}
