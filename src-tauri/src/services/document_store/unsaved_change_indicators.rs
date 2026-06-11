// Implements manuscript and document-store behavior for Unsaved change indicators. Service
// functions own validation and workspace updates behind thin Tauri commands.
use crate::models::document_store_unsaved_change_indicators::{
    UnsavedChangeIndicatorRequest, UnsavedChangeIndicatorResponse,
};

/// Implements the unsaved change indicator status operation for Unsaved change indicators.
pub fn unsaved_change_indicator_status(
    request: UnsavedChangeIndicatorRequest,
) -> Result<UnsavedChangeIndicatorResponse, String> {
    let title =
        if request.title.trim().is_empty() { "Untitled document" } else { request.title.trim() };
    let has_document = request
        .document_id
        .as_deref()
        .map(|document_id| !document_id.trim().is_empty())
        .unwrap_or(false);

    if !has_document {
        return Ok(UnsavedChangeIndicatorResponse {
            status: "clean".to_string(),
            label: "No document open".to_string(),
            tab_badge: None,
            title_suffix: String::new(),
            can_save: false,
            aria_label: "No document is open.".to_string(),
        });
    }

    if request.saving {
        return Ok(UnsavedChangeIndicatorResponse {
            status: "saving".to_string(),
            label: "Saving".to_string(),
            tab_badge: Some("Saving".to_string()),
            title_suffix: "Saving".to_string(),
            can_save: false,
            aria_label: format!("{title} is saving."),
        });
    }

    if request.dirty {
        return Ok(UnsavedChangeIndicatorResponse {
            status: "dirty".to_string(),
            label: "Unsaved changes".to_string(),
            tab_badge: Some("Modified".to_string()),
            title_suffix: "Unsaved".to_string(),
            can_save: true,
            aria_label: format!("{title} has unsaved changes."),
        });
    }

    Ok(UnsavedChangeIndicatorResponse {
        status: "clean".to_string(),
        label: "Saved".to_string(),
        tab_badge: None,
        title_suffix: String::new(),
        can_save: false,
        aria_label: format!("{title} is saved with {} words.", request.word_count),
    })
}
