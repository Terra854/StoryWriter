// Locks the Tauri command contract for Activity Bar Modes and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_activity_bar_modes::activity_bar_modes;
use storytelling_ai_canvas_lib::models::document_store_activity_bar_modes::ActivityBarModesRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that activity bar modes command reports project specific modes.
#[test]
fn activity_bar_modes_command_reports_project_specific_modes() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Modes Project").expect("create");

    let response = activity_bar_modes(ActivityBarModesRequest { project_path: Some(project.path) })
        .expect("modes");

    let files = response.modes.iter().find(|mode| mode.id == "files").expect("files mode");
    let ai = response.modes.iter().find(|mode| mode.id == "ai").expect("ai mode");

    assert_eq!(response.active_mode, "files");
    assert!(files.enabled);
    assert_eq!(files.item_count, 1);
    assert!(!ai.enabled);
}
