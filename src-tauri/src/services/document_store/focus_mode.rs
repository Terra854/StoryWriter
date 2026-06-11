// Implements manuscript and document-store behavior for Focus mode. Service functions own
// validation and workspace updates behind thin Tauri commands.
use crate::models::document_store_focus_mode::{FocusModeRequest, FocusModeResponse};

/// Implements the focus mode status operation for Focus mode.
pub fn focus_mode_status(request: FocusModeRequest) -> Result<FocusModeResponse, String> {
    if !request.project_open {
        return Ok(FocusModeResponse {
            enabled: false,
            sidebar_visible: request.sidebar_visible,
            context_visible: request.context_visible,
            context_reveal_mode: request.context_reveal_mode,
            editor_available: false,
            exit_label: "Enter focus mode".to_string(),
            disabled_reason: Some("Open a project before using focus mode.".to_string()),
        });
    }

    if request.enabled {
        Ok(FocusModeResponse {
            enabled: true,
            sidebar_visible: false,
            context_visible: false,
            context_reveal_mode: false,
            editor_available: request.active_document,
            exit_label: "Exit focus mode".to_string(),
            disabled_reason: None,
        })
    } else {
        Ok(FocusModeResponse {
            enabled: false,
            sidebar_visible: request.sidebar_visible,
            context_visible: request.context_visible,
            context_reveal_mode: request.context_reveal_mode,
            editor_available: request.active_document,
            exit_label: "Enter focus mode".to_string(),
            disabled_reason: None,
        })
    }
}
