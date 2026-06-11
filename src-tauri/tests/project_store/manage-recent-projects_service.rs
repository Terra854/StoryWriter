// Exercises Manage Recent Projects service behavior below the Tauri command layer.
use std::fs;
use std::thread;
use std::time::Duration;

use storytelling_ai_canvas_lib::models::project_store_manage_recent_projects::ManageRecentProjectsRequest;
use storytelling_ai_canvas_lib::services::project_store::manage_recent_projects::manage_recent_projects;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::project_store::recent_projects;

/// Checks that service refreshes recent projects and preserves recency order.
#[test]
fn service_refreshes_recent_projects_and_preserves_recency_order() {
    let parent = tempfile::tempdir().expect("temp parent");
    let app_data = tempfile::tempdir().expect("temp app data");
    let first = project_lifecycle::create_project(parent.path(), "First Project").expect("first");
    project_lifecycle::save_document(&first.path, "story-main", "chapter-1", "one two three")
        .expect("save first");
    recent_projects::remember_project_from_root(app_data.path(), &first.path)
        .expect("remember first");

    thread::sleep(Duration::from_secs(1));

    let second =
        project_lifecycle::create_project(parent.path(), "Second Project").expect("second");
    recent_projects::remember_project_from_root(app_data.path(), &second.path)
        .expect("remember second");

    let response = manage_recent_projects(
        app_data.path(),
        ManageRecentProjectsRequest { include_missing: true },
    )
    .expect("manage recents");

    assert_eq!(response.visible_count, 2);
    assert_eq!(response.recent_projects[0].name, "Second Project");
    assert_eq!(response.recent_projects[1].name, "First Project");
    assert_eq!(response.recent_projects[1].word_count, 3);
}

/// Checks that service reports missing projects without dropping them.
#[test]
fn service_reports_missing_projects_without_dropping_them() {
    let parent = tempfile::tempdir().expect("temp parent");
    let app_data = tempfile::tempdir().expect("temp app data");
    let project =
        project_lifecycle::create_project(parent.path(), "Missing Later").expect("project");
    recent_projects::remember_project_from_root(app_data.path(), &project.path).expect("remember");

    fs::remove_dir_all(&project.path).expect("remove project folder");

    let with_missing = manage_recent_projects(
        app_data.path(),
        ManageRecentProjectsRequest { include_missing: true },
    )
    .expect("manage with missing");
    assert_eq!(with_missing.visible_count, 1);
    assert_eq!(with_missing.missing_count, 1);
    assert!(with_missing.recent_projects[0].missing);

    let without_missing = manage_recent_projects(
        app_data.path(),
        ManageRecentProjectsRequest { include_missing: false },
    )
    .expect("manage without missing");
    assert_eq!(without_missing.visible_count, 0);
    assert_eq!(without_missing.missing_count, 1);
    assert!(without_missing.recent_projects.is_empty());
}
