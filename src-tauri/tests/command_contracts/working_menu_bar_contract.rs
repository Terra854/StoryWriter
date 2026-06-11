// Locks the Tauri command contract for Working Menu Bar and protects the payload shape consumed
// by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::app_shell_working_menu_bar::working_menu_bar_status;
use storytelling_ai_canvas_lib::models::app_shell_working_menu_bar::WorkingMenuBarRequest;

/// Checks that working menu bar command returns disabled reasons.
#[test]
fn working_menu_bar_command_returns_disabled_reasons() {
    let status = working_menu_bar_status(WorkingMenuBarRequest {
        project_open: true,
        active_document: true,
        ai_configured: false,
        unsaved_changes: false,
    })
    .expect("menu status");

    let ai_continue =
        status.commands.iter().find(|command| command.action == "aiContinue").expect("ai command");

    assert!(!ai_continue.enabled);
    assert_eq!(
        ai_continue.disabled_reason.as_deref(),
        Some("Configure and validate a model profile before running AI commands.")
    );
}
