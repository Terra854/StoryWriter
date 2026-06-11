// Exercises Focus Mode service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::document_store_focus_mode::FocusModeRequest;
use storytelling_ai_canvas_lib::services::document_store::focus_mode::focus_mode_status;

/// Checks that focus mode is disabled without project context.
#[test]
fn focus_mode_is_disabled_without_project_context() {
    let response = focus_mode_status(FocusModeRequest {
        project_open: false,
        active_document: false,
        enabled: true,
        sidebar_visible: true,
        context_visible: false,
        context_reveal_mode: false,
    })
    .expect("focus mode response");

    assert!(!response.enabled);
    assert_eq!(
        response.disabled_reason.as_deref(),
        Some("Open a project before using focus mode.")
    );
    assert!(response.sidebar_visible);
}
