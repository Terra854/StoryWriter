// Exercises Remove Recent Project service behavior below the Tauri command layer.
use std::path::Path;

use storytelling_ai_canvas_lib::models::project_store_manage_recent_projects::RemoveRecentProjectRequest;
use storytelling_ai_canvas_lib::services::project_store::manage_recent_projects::remove_recent_project_entry;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::project_store::recent_projects;

/// Checks that service removes recent project reference without deleting files.
#[test]
fn service_removes_recent_project_reference_without_deleting_files() {
    let parent = tempfile::tempdir().expect("temp parent");
    let app_data = tempfile::tempdir().expect("temp app data");
    let project =
        project_lifecycle::create_project(parent.path(), "Remove Reference").expect("project");
    recent_projects::remember_project_from_root(app_data.path(), &project.path).expect("remember");

    let response = remove_recent_project_entry(
        app_data.path(),
        RemoveRecentProjectRequest { root_path: project.path.clone() },
    )
    .expect("remove reference");

    assert_eq!(response.removed_root_path, project.path);
    assert!(response.project_files_preserved);
    assert!(response.recent_projects.is_empty());
    assert!(Path::new(&project.path).join("storywriter.project.json").exists());
}
