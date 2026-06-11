// Exercises Working Menu Bar service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::app_shell_working_menu_bar::WorkingMenuBarRequest;
use storytelling_ai_canvas_lib::services::app_shell::working_menu_bar::working_menu_bar_status;

/// Checks that save all is only enabled when the active document is dirty.
#[test]
fn save_all_is_only_enabled_when_the_active_document_is_dirty() {
    let clean = working_menu_bar_status(WorkingMenuBarRequest {
        project_open: true,
        active_document: true,
        ai_configured: false,
        unsaved_changes: false,
    });
    let dirty = working_menu_bar_status(WorkingMenuBarRequest {
        project_open: true,
        active_document: true,
        ai_configured: false,
        unsaved_changes: true,
    });

    let clean_save_all =
        clean.commands.iter().find(|command| command.action == "saveAll").expect("clean save all");
    let dirty_save_all =
        dirty.commands.iter().find(|command| command.action == "saveAll").expect("dirty save all");

    assert!(!clean_save_all.enabled);
    assert_eq!(
        clean_save_all.disabled_reason.as_deref(),
        Some("There are no unsaved document changes.")
    );
    assert!(dirty_save_all.enabled);
    assert!(dirty_save_all.disabled_reason.is_none());
}
