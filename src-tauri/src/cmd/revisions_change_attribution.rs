// Exposes Revisions change attribution operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::revision_attribution::{
    RevisionAttributionRequest, RevisionAttributionResponse,
};

/// Handles the summarize revision attribution Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn summarize_revision_attribution(
    request: RevisionAttributionRequest,
) -> Result<RevisionAttributionResponse, String> {
    crate::services::revisions::change_attribution::summarize_revision_attribution(request)
}
