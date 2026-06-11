// Exposes Continuity operations as Tauri commands. Command functions deserialize renderer
// payloads, delegate to services, and return frontend-safe errors.
use crate::models::continuity_inline_warnings::{
    InlineContinuityWarningsRequest, InlineContinuityWarningsResponse,
};
use crate::models::continuity_issue_state::{
    ContinuityIssueStateResponse, PlannedRevisionFromContinuityIssueRequest,
    UpdateContinuityIssueStateRequest,
};

/// Handles the get continuity warnings Tauri command by validating inputs and delegating to
/// backend services.
#[tauri::command]
pub fn get_continuity_warnings(
    request: InlineContinuityWarningsRequest,
) -> Result<InlineContinuityWarningsResponse, String> {
    Ok(crate::services::continuity::inline_warnings::project_inline_continuity_warnings(request))
}

/// Handles the update continuity issue state Tauri command by validating inputs and delegating
/// to backend services.
#[tauri::command]
pub fn update_continuity_issue_state(
    request: UpdateContinuityIssueStateRequest,
) -> Result<ContinuityIssueStateResponse, String> {
    crate::services::continuity::continuity_issue_state::update_continuity_issue_state(request)
}

/// Handles the create planned revision from continuity issue Tauri command by validating
/// inputs and delegating to backend services.
#[tauri::command]
pub fn create_planned_revision_from_continuity_issue(
    request: PlannedRevisionFromContinuityIssueRequest,
) -> Result<ContinuityIssueStateResponse, String> {
    crate::services::continuity::continuity_issue_state::create_planned_revision_from_continuity_issue(
        request,
    )
}
