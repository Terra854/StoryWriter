// Locks the Tauri command contract for Command Palette and protects the payload shape consumed
// by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::app_shell_command_palette::command_palette_items;
use storytelling_ai_canvas_lib::models::app_shell_command_palette::CommandPaletteRequest;

/// Checks that command palette command searches real commands.
#[test]
fn command_palette_command_searches_real_commands() {
    let response = command_palette_items(CommandPaletteRequest {
        query: "save".to_string(),
        project_open: true,
        active_document: true,
        ai_configured: false,
        unsaved_changes: true,
    })
    .expect("palette");

    assert_eq!(response.items.len(), 1);
    assert_eq!(response.items[0].action, "save");
    assert!(response.items[0].enabled);
}
