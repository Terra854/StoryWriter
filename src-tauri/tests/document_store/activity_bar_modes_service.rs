// Exercises Activity Bar Modes service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::document_store_activity_bar_modes::ActivityBarModesRequest;
use storytelling_ai_canvas_lib::services::document_store::activity_bar_modes::activity_bar_modes;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that activity bar modes enable project modes after project is open.
#[test]
fn activity_bar_modes_enable_project_modes_after_project_is_open() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Modes Project").expect("create");

    let response = activity_bar_modes(ActivityBarModesRequest { project_path: Some(project.path) })
        .expect("modes");

    let files = response.modes.iter().find(|mode| mode.id == "files").expect("files mode");
    let search = response.modes.iter().find(|mode| mode.id == "search").expect("search mode");
    let ai = response.modes.iter().find(|mode| mode.id == "ai").expect("ai mode");

    assert!(files.enabled);
    assert!(search.enabled);
    assert_eq!(files.item_count, 1);
    assert!(!ai.enabled);
}

/// Checks that activity bar modes disable project modes without project.
#[test]
fn activity_bar_modes_disable_project_modes_without_project() {
    let response =
        activity_bar_modes(ActivityBarModesRequest { project_path: None }).expect("modes");

    let files = response.modes.iter().find(|mode| mode.id == "files").expect("files mode");
    assert!(!files.enabled);
    assert_eq!(files.item_count, 0);
}
