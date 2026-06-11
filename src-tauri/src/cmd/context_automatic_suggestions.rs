// Exposes Context automatic suggestions operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::context_automatic_suggestions::{
    AutomaticContextSuggestionsRequest, AutomaticContextSuggestionsResponse,
};

/// Handles the suggest automatic context entries Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn suggest_automatic_context_entries(
    request: AutomaticContextSuggestionsRequest,
) -> Result<AutomaticContextSuggestionsResponse, String> {
    crate::services::context::automatic_suggestions::suggest_automatic_context_entries(request)
}
