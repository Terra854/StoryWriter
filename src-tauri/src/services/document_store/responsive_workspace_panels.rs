// Implements manuscript and document-store behavior for Responsive workspace panels. Service
// functions own validation and workspace updates behind thin Tauri commands.
use crate::models::document_store_responsive_workspace_panels::{
    ResponsiveWorkspacePanelsRequest, ResponsiveWorkspacePanelsResponse,
};

/// Implements the responsive workspace panels status operation for Responsive workspace
/// panels.
pub fn responsive_workspace_panels_status(
    request: ResponsiveWorkspacePanelsRequest,
) -> Result<ResponsiveWorkspacePanelsResponse, String> {
    let mode = request
        .mode
        .as_deref()
        .filter(|value| matches!(*value, "wide" | "medium" | "compact"))
        .map(str::to_string)
        .unwrap_or_else(|| mode_for_width(request.viewport_width.unwrap_or(u32::MAX)));
    let allow_both_panels = mode == "wide";
    let disabled_reason = if request.project_open {
        None
    } else {
        Some("Open a project before changing workspace panels.".to_string())
    };

    if !request.project_open || request.focus_mode {
        return Ok(ResponsiveWorkspacePanelsResponse {
            mode: mode.clone(),
            allow_both_panels,
            sidebar_visible: if request.focus_mode { false } else { request.sidebar_visible },
            context_visible: if request.focus_mode { false } else { request.context_visible },
            context_reveal_mode: if request.focus_mode {
                false
            } else {
                request.context_reveal_mode
            },
            right_panel_reachable: request.project_open,
            body_class_name: format!("responsive-{mode}"),
            disabled_reason,
        });
    }

    if allow_both_panels {
        return Ok(ResponsiveWorkspacePanelsResponse {
            mode: mode.clone(),
            allow_both_panels,
            sidebar_visible: request.sidebar_visible,
            context_visible: request.context_visible,
            context_reveal_mode: request.context_reveal_mode,
            right_panel_reachable: true,
            body_class_name: format!("responsive-{mode}"),
            disabled_reason: None,
        });
    }

    let (sidebar_visible, context_visible, context_reveal_mode) =
        if request.sidebar_visible && request.context_visible {
            let prefer_context = request.preferred_panel.as_deref() == Some("context")
                || request.context_reveal_mode;
            (!prefer_context, prefer_context, prefer_context)
        } else {
            (request.sidebar_visible, request.context_visible, request.context_visible)
        };

    Ok(ResponsiveWorkspacePanelsResponse {
        mode: mode.clone(),
        allow_both_panels,
        sidebar_visible,
        context_visible,
        context_reveal_mode,
        right_panel_reachable: true,
        body_class_name: format!("responsive-{mode}"),
        disabled_reason: None,
    })
}

/// Implements the mode for width operation for Responsive workspace panels.
fn mode_for_width(width: u32) -> String {
    if width <= 920 {
        "compact".to_string()
    } else if width <= 1180 {
        "medium".to_string()
    } else {
        "wide".to_string()
    }
}
