// Locks the Tauri command contract for Keyboard Shortcuts and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::app_shell_keyboard_shortcuts::keyboard_shortcuts_status;
use storytelling_ai_canvas_lib::models::app_shell_keyboard_shortcuts::KeyboardShortcutsRequest;

/// Checks that keyboard shortcuts command returns platform labels and disabled reasons.
#[test]
fn keyboard_shortcuts_command_returns_platform_labels_and_disabled_reasons() {
    let response = keyboard_shortcuts_status(KeyboardShortcutsRequest {
        platform: Some("windows".to_string()),
        project_open: true,
        active_document: false,
        ai_configured: false,
        unsaved_changes: false,
        alternate_document_count: 1,
        open_document_count: 0,
    })
    .expect("shortcut status");

    let palette = response
        .shortcuts
        .iter()
        .find(|shortcut| shortcut.id == "commandPalette")
        .expect("palette shortcut");
    assert_eq!(palette.shortcut, "Ctrl+K");
    assert!(palette.enabled);

    let save =
        response.shortcuts.iter().find(|shortcut| shortcut.id == "save").expect("save shortcut");
    assert_eq!(save.shortcut, "Ctrl+S");
    assert!(!save.enabled);
    assert_eq!(
        save.disabled_reason.as_deref(),
        Some("Open a project document before using document commands.")
    );
}
