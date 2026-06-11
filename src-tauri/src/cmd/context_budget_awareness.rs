// Exposes Context budget awareness operations as Tauri commands. Command functions deserialize
// renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::context_budget_awareness::{
    ContextBudgetAwarenessRequest, ContextBudgetAwarenessResponse,
};

/// Handles the summarize context budget Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn summarize_context_budget(
    request: ContextBudgetAwarenessRequest,
) -> Result<ContextBudgetAwarenessResponse, String> {
    crate::services::context::budget_awareness::summarize_context_budget(request)
}
