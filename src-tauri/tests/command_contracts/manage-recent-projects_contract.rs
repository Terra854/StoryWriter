// Locks the Tauri command contract for Manage Recent Projects and protects the payload shape
// consumed by the TypeScript frontend.
use std::sync::Mutex;

use storytelling_ai_canvas_lib::cmd::project::create_project;
use storytelling_ai_canvas_lib::cmd::project_store_manage_recent_projects::manage_recent_projects;
use storytelling_ai_canvas_lib::models::project_store_manage_recent_projects::ManageRecentProjectsRequest;

/// Shares ENV LOCK across tests that need serialized access to global process state.
static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Checks that manage recent projects command returns real recent history.
#[test]
fn manage_recent_projects_command_returns_real_recent_history() {
    let _guard = ENV_LOCK.lock().expect("env lock");
    let parent = tempfile::tempdir().expect("temp parent");
    let app_data = tempfile::tempdir().expect("temp app data");
    std::env::set_var("STORYWRITER_APP_DATA_DIR", app_data.path());

    let created =
        create_project("Managed Recent".to_string(), parent.path().to_string_lossy().to_string())
            .expect("create project");

    let response = manage_recent_projects(ManageRecentProjectsRequest { include_missing: true })
        .expect("manage recents");

    assert_eq!(response.visible_count, 1);
    assert_eq!(response.missing_count, 0);
    assert_eq!(response.recent_projects[0].name, "Managed Recent");
    assert_eq!(response.recent_projects[0].root_path, created.path);
    assert_eq!(response.recent_projects[0].story_count, 1);

    std::env::remove_var("STORYWRITER_APP_DATA_DIR");
}
