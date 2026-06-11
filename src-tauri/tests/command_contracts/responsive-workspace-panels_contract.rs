// Locks the Tauri command contract for Responsive Workspace Panels and protects the payload
// shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_responsive_workspace_panels::responsive_workspace_panels_status;
use storytelling_ai_canvas_lib::models::document_store_responsive_workspace_panels::ResponsiveWorkspacePanelsRequest;

/// Checks that responsive workspace panels command collapses one panel for compact layout.
#[test]
fn responsive_workspace_panels_command_collapses_one_panel_for_compact_layout() {
    let response = responsive_workspace_panels_status(ResponsiveWorkspacePanelsRequest {
        viewport_width: Some(820),
        mode: None,
        project_open: true,
        focus_mode: false,
        sidebar_visible: true,
        context_visible: true,
        context_reveal_mode: false,
        preferred_panel: Some("context".to_string()),
    })
    .expect("responsive panel response");

    assert_eq!(response.mode, "compact");
    assert!(!response.allow_both_panels);
    assert!(!response.sidebar_visible);
    assert!(response.context_visible);
    assert!(response.context_reveal_mode);
    assert!(response.right_panel_reachable);
}
