// Implements manuscript and document-store behavior for Close project safely. Service
// functions own validation and workspace updates behind thin Tauri commands.
use crate::models::document_store_close_project_safely::{
    CloseProjectSafetyRequest, CloseProjectSafetyResponse,
};

/// Implements the close project safety status operation for Close project safely.
pub fn close_project_safety_status(
    request: CloseProjectSafetyRequest,
) -> Result<CloseProjectSafetyResponse, String> {
    if request.dirty_document_count == 0 {
        return Ok(CloseProjectSafetyResponse {
            can_close_immediately: true,
            requires_decision: false,
            dirty_document_count: 0,
            message: "No unsaved document changes.".to_string(),
            available_actions: vec!["close".to_string()],
        });
    }

    Ok(CloseProjectSafetyResponse {
        can_close_immediately: false,
        requires_decision: true,
        dirty_document_count: request.dirty_document_count,
        message: format!(
            "{} unsaved document{} must be saved or discarded before closing the project.",
            request.dirty_document_count,
            if request.dirty_document_count == 1 { "" } else { "s" }
        ),
        available_actions: vec![
            "save_and_close".to_string(),
            "discard_and_close".to_string(),
            "cancel".to_string(),
        ],
    })
}
