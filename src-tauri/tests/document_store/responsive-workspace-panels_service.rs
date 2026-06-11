// Exercises Responsive Workspace Panels service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::document_store_responsive_workspace_panels::ResponsiveWorkspacePanelsRequest;
use storytelling_ai_canvas_lib::services::document_store::responsive_workspace_panels::responsive_workspace_panels_status;

/// Checks that responsive workspace panels preserve both panels on wide layout.
#[test]
fn responsive_workspace_panels_preserve_both_panels_on_wide_layout() {
    let response = responsive_workspace_panels_status(ResponsiveWorkspacePanelsRequest {
        viewport_width: Some(1400),
        mode: None,
        project_open: true,
        focus_mode: false,
        sidebar_visible: true,
        context_visible: true,
        context_reveal_mode: false,
        preferred_panel: None,
    })
    .expect("responsive panel response");

    assert_eq!(response.mode, "wide");
    assert!(response.allow_both_panels);
    assert!(response.sidebar_visible);
    assert!(response.context_visible);
}

/// Checks that responsive workspace panels stay disabled without project.
#[test]
fn responsive_workspace_panels_stay_disabled_without_project() {
    let response = responsive_workspace_panels_status(ResponsiveWorkspacePanelsRequest {
        viewport_width: Some(800),
        mode: None,
        project_open: false,
        focus_mode: false,
        sidebar_visible: true,
        context_visible: true,
        context_reveal_mode: false,
        preferred_panel: None,
    })
    .expect("responsive panel response");

    assert_eq!(
        response.disabled_reason.as_deref(),
        Some("Open a project before changing workspace panels.")
    );
    assert!(!response.right_panel_reachable);
}
