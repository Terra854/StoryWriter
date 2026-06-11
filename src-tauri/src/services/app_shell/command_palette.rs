// Implements backend service logic for Command palette. Service modules own business rules so
// command handlers remain small and predictable.
use crate::models::app_shell_command_palette::{
    CommandPaletteItem, CommandPaletteRequest, CommandPaletteResponse,
};

/// Implements the command palette items operation for Command palette.
pub fn command_palette_items(request: CommandPaletteRequest) -> CommandPaletteResponse {
    let query = request.query.trim().to_lowercase();
    let items = seed_items(&request)
        .into_iter()
        .filter(|item| {
            query.is_empty()
                || item.title.to_lowercase().contains(&query)
                || item.group.to_lowercase().contains(&query)
                || item.action.to_lowercase().contains(&query)
        })
        .collect();

    CommandPaletteResponse { items }
}

/// Implements the seed items operation for Command palette.
fn seed_items(request: &CommandPaletteRequest) -> Vec<CommandPaletteItem> {
    vec![
        item("project.open", "Project", "Open Project", "openProject", Some("Ctrl+O"), true, None),
        item(
            "document.save",
            "Document",
            "Save Document",
            "save",
            Some("Ctrl+S"),
            request.active_document,
            Some("Open a project document before saving."),
        ),
        item(
            "search.findProject",
            "Search",
            "Find In Project",
            "findProject",
            Some("Ctrl+Shift+F"),
            request.project_open,
            Some("Open a project before searching it."),
        ),
        item(
            "view.toggleSidebar",
            "View",
            "Toggle Sidebar",
            "toggleSidebar",
            Some("Ctrl+B"),
            request.project_open,
            Some("Open a project before changing workspace panels."),
        ),
        item(
            "view.resetPanels",
            "View",
            "Reset Workspace Panels",
            "resetWorkspacePanels",
            None,
            request.project_open,
            Some("Open a project before changing workspace panels."),
        ),
        item(
            "view.focusMode",
            "View",
            "Toggle Focus Mode",
            "focusMode",
            Some("Ctrl+."),
            request.project_open,
            Some("Open a project before changing workspace panels."),
        ),
        item(
            "ai.continue",
            "AI",
            "Continue From Cursor",
            "aiContinue",
            Some("Ctrl+Enter"),
            request.active_document && request.ai_configured,
            Some("Configure and validate a model profile before running AI commands."),
        ),
        item(
            "settings.open",
            "Settings",
            "Open Settings",
            "openSettings",
            Some("Ctrl+,"),
            true,
            None,
        ),
    ]
}

/// Implements the item operation for Command palette.
fn item(
    id: &str,
    group: &str,
    title: &str,
    action: &str,
    shortcut: Option<&str>,
    enabled: bool,
    disabled_reason: Option<&str>,
) -> CommandPaletteItem {
    CommandPaletteItem {
        id: id.to_string(),
        group: group.to_string(),
        title: title.to_string(),
        action: action.to_string(),
        shortcut: shortcut.map(str::to_string),
        enabled,
        disabled_reason: if enabled { None } else { disabled_reason.map(str::to_string) },
    }
}
