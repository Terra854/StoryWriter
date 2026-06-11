// Locks the Tauri command contract for Focus Mode and protects the payload shape consumed by
// the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_focus_mode::focus_mode_status;
use storytelling_ai_canvas_lib::models::document_store_focus_mode::FocusModeRequest;

/// Checks that focus mode command collapses workspace panels.
#[test]
fn focus_mode_command_collapses_workspace_panels() {
    let response = focus_mode_status(FocusModeRequest {
        project_open: true,
        active_document: true,
        enabled: true,
        sidebar_visible: true,
        context_visible: true,
        context_reveal_mode: true,
    })
    .expect("focus mode response");

    assert!(response.enabled);
    assert!(!response.sidebar_visible);
    assert!(!response.context_visible);
    assert!(!response.context_reveal_mode);
    assert!(response.editor_available);
    assert_eq!(response.exit_label, "Exit focus mode");
}
