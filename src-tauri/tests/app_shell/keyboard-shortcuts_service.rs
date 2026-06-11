// Exercises Keyboard Shortcuts service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::app_shell_keyboard_shortcuts::KeyboardShortcutsRequest;
use storytelling_ai_canvas_lib::services::app_shell::keyboard_shortcuts::keyboard_shortcuts_status;

/// Checks that keyboard shortcuts service normalizes linux and mac labels.
#[test]
fn keyboard_shortcuts_service_normalizes_linux_and_mac_labels() {
    let linux = keyboard_shortcuts_status(KeyboardShortcutsRequest {
        platform: Some("unknown".to_string()),
        project_open: true,
        active_document: true,
        ai_configured: true,
        unsaved_changes: true,
        alternate_document_count: 2,
        open_document_count: 2,
    });
    let mac = keyboard_shortcuts_status(KeyboardShortcutsRequest {
        platform: Some("macos".to_string()),
        project_open: true,
        active_document: true,
        ai_configured: true,
        unsaved_changes: true,
        alternate_document_count: 2,
        open_document_count: 2,
    });

    assert_eq!(linux.platform, "linux");
    assert_eq!(
        linux.shortcuts.iter().find(|shortcut| shortcut.id == "settings").unwrap().shortcut,
        "Ctrl+,"
    );
    assert_eq!(mac.platform, "mac");
    assert_eq!(
        mac.shortcuts.iter().find(|shortcut| shortcut.id == "settings").unwrap().shortcut,
        "⌘,"
    );
}

/// Checks that keyboard shortcuts service disables unavailable tab movement.
#[test]
fn keyboard_shortcuts_service_disables_unavailable_tab_movement() {
    let response = keyboard_shortcuts_status(KeyboardShortcutsRequest {
        platform: Some("linux".to_string()),
        project_open: true,
        active_document: true,
        ai_configured: true,
        unsaved_changes: false,
        alternate_document_count: 1,
        open_document_count: 1,
    });

    let next_tab = response
        .shortcuts
        .iter()
        .find(|shortcut| shortcut.id == "nextTab")
        .expect("next tab shortcut");
    assert!(!next_tab.enabled);
    assert_eq!(
        next_tab.disabled_reason.as_deref(),
        Some("There is no other document tab to switch to.")
    );
}
