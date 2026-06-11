// Implements manuscript and document-store behavior for Activity bar modes. Service functions
// own validation and workspace updates behind thin Tauri commands.
use std::path::Path;

use crate::models::document_store_activity_bar_modes::{
    ActivityBarModeView, ActivityBarModesRequest, ActivityBarModesResponse,
};
use crate::services::document_store::project_tree_navigation::project_tree_navigation;
use crate::services::project_store::project_lifecycle;

/// Implements the activity bar modes operation for Activity bar modes.
pub fn activity_bar_modes(
    request: ActivityBarModesRequest,
) -> Result<ActivityBarModesResponse, String> {
    let project_path = request.project_path.unwrap_or_default();
    let project_open = !project_path.trim().is_empty();
    let (document_count, world_entry_count) = if project_open {
        let workspace = project_lifecycle::read_workspace(Path::new(&project_path))?;
        let tree = project_tree_navigation(
            crate::models::document_store_project_tree_navigation::ProjectTreeNavigationRequest {
                project_path: project_path.clone(),
            },
        )?;
        (workspace.documents.len(), tree.world_entry_count)
    } else {
        (0, 0)
    };

    Ok(ActivityBarModesResponse {
        active_mode: "files".to_string(),
        modes: vec![
            mode(
                "files",
                "Stories",
                project_open,
                document_count,
                "Open or create project documents to populate the story tree.",
            ),
            mode(
                "search",
                "Search",
                project_open,
                document_count,
                "Search indexes saved project files.",
            ),
            mode("ai", "AI", false, 0, "Configure a model profile before running AI workflows."),
            mode(
                "history",
                "Revisions",
                project_open,
                0,
                "Saved edits will create revision entries as document workflows expand.",
            ),
            mode(
                "world",
                "World",
                project_open,
                world_entry_count,
                "World entries will appear after worldbuilding storage is implemented.",
            ),
            mode(
                "continuity",
                "Continuity",
                false,
                0,
                "Continuity audits require the continuity workflow.",
            ),
        ],
    })
}

/// Implements the mode operation for Activity bar modes.
fn mode(
    id: &str,
    title: &str,
    enabled: bool,
    item_count: usize,
    message: &str,
) -> ActivityBarModeView {
    ActivityBarModeView {
        id: id.to_string(),
        title: title.to_string(),
        enabled,
        item_count,
        message: message.to_string(),
    }
}
