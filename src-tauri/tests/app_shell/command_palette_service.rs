// Exercises Command Palette service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::app_shell_command_palette::CommandPaletteRequest;
use storytelling_ai_canvas_lib::services::app_shell::command_palette::command_palette_items;

/// Checks that command palette marks ai commands disabled until configured.
#[test]
fn command_palette_marks_ai_commands_disabled_until_configured() {
    let response = command_palette_items(CommandPaletteRequest {
        query: "continue".to_string(),
        project_open: true,
        active_document: true,
        ai_configured: false,
        unsaved_changes: false,
    });

    let item = response.items.first().expect("ai command");

    assert_eq!(item.action, "aiContinue");
    assert!(!item.enabled);
    assert_eq!(
        item.disabled_reason.as_deref(),
        Some("Configure and validate a model profile before running AI commands.")
    );
}
