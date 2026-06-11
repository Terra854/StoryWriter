// Implements backend service logic for Working menu bar. Service modules own business rules so
// command handlers remain small and predictable.
use crate::models::app_shell_working_menu_bar::{
    WorkingMenuBarRequest, WorkingMenuBarStatus, WorkingMenuCommandStatus,
};

/// Implements the working menu bar status operation for Working menu bar.
pub fn working_menu_bar_status(request: WorkingMenuBarRequest) -> WorkingMenuBarStatus {
    let mut commands = Vec::new();

    push(&mut commands, "File", "openProject", "Open project", true, None);
    push(
        &mut commands,
        "File",
        "save",
        "Save",
        request.active_document,
        Some("Open a project document before saving."),
    );
    push(
        &mut commands,
        "File",
        "saveAll",
        "Save all",
        request.active_document && request.unsaved_changes,
        Some("There are no unsaved document changes."),
    );
    push(
        &mut commands,
        "File",
        "export",
        "Export manuscript",
        false,
        Some("Export workflows are not implemented in this phase."),
    );
    push(
        &mut commands,
        "Edit",
        "findProject",
        "Find in project",
        request.project_open,
        Some("Open a project before searching it."),
    );
    push(
        &mut commands,
        "View",
        "openPalette",
        "Command palette",
        request.project_open,
        Some("Open a project before using the command palette."),
    );
    push(
        &mut commands,
        "AI",
        "aiContinue",
        "Continue from cursor",
        request.active_document && request.ai_configured,
        Some("Configure and validate a model profile before running AI commands."),
    );
    push(
        &mut commands,
        "Window",
        "focusTab",
        "Focus document tab",
        request.active_document,
        Some("Open a project document before switching tabs."),
    );

    WorkingMenuBarStatus { commands }
}

/// Implements the push operation for Working menu bar.
fn push(
    commands: &mut Vec<WorkingMenuCommandStatus>,
    menu: &str,
    action: &str,
    label: &str,
    enabled: bool,
    disabled_reason: Option<&str>,
) {
    commands.push(WorkingMenuCommandStatus {
        menu: menu.to_string(),
        action: action.to_string(),
        label: label.to_string(),
        enabled,
        disabled_reason: if enabled { None } else { disabled_reason.map(str::to_string) },
    });
}
