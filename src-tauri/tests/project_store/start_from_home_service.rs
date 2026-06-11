// Exercises Start From Home service behavior below the Tauri command layer.
use std::fs;

use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::project_store::recent_projects;

/// Checks that create project writes revamp layout without mock project file.
#[test]
fn create_project_writes_revamp_layout_without_mock_project_file() {
    let parent = tempfile::tempdir().expect("temp parent");
    let app_data = tempfile::tempdir().expect("temp app data");

    let project = project_lifecycle::create_project(parent.path(), "My Book").expect("project");
    let project_root = std::path::Path::new(&project.path);

    assert!(project_root.join("storywriter.project.json").exists());
    assert!(project_root.join("settings.json").exists());
    assert!(project_root.join("workspace-state.json").exists());
    assert!(project_root.join("stories").exists());
    assert!(project_root.join("world/entries").exists());
    assert!(!project_root.join("ai/model-profiles.json").exists());
    assert!(!project_root.join("project.json").exists());

    let recents = recent_projects::remember_project_from_root(app_data.path(), project_root)
        .expect("recents");
    assert_eq!(recents[0].name, "My Book");
    assert_eq!(recents[0].root_path, project.path);
    assert!(!recents[0].missing);
}

/// Checks that recent projects mark missing without deleting files.
#[test]
fn recent_projects_mark_missing_without_deleting_files() {
    let parent = tempfile::tempdir().expect("temp parent");
    let app_data = tempfile::tempdir().expect("temp app data");

    let project =
        project_lifecycle::create_project(parent.path(), "Removed Later").expect("project");
    recent_projects::remember_project_from_root(app_data.path(), &project.path).expect("remember");

    fs::remove_dir_all(&project.path).expect("remove fixture project");
    let recents = recent_projects::list_recent_projects(app_data.path()).expect("list");

    assert_eq!(recents.len(), 1);
    assert_eq!(recents[0].name, "Removed Later");
    assert!(recents[0].missing);

    let recents = recent_projects::remove_recent_project(app_data.path(), &project.path)
        .expect("remove recent");
    assert!(recents.is_empty());
}
