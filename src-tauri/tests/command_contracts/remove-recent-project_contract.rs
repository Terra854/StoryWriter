// Locks the Tauri command contract for Remove Recent Project and protects the payload shape
// consumed by the TypeScript frontend.
use std::path::Path;
use std::sync::Mutex;

use storytelling_ai_canvas_lib::cmd::project::create_project;
use storytelling_ai_canvas_lib::cmd::project_store_manage_recent_projects::remove_recent_project_entry;
use storytelling_ai_canvas_lib::models::project_store_manage_recent_projects::RemoveRecentProjectRequest;

/// Shares ENV LOCK across tests that need serialized access to global process state.
static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Checks that remove recent project command preserves project files.
#[test]
fn remove_recent_project_command_preserves_project_files() {
    let _guard = ENV_LOCK.lock().expect("env lock");
    let parent = tempfile::tempdir().expect("temp parent");
    let app_data = tempfile::tempdir().expect("temp app data");
    std::env::set_var("STORYWRITER_APP_DATA_DIR", app_data.path());

    let created =
        create_project("Keep Files".to_string(), parent.path().to_string_lossy().to_string())
            .expect("create project");
    let root_path = created.path.clone();

    let response =
        remove_recent_project_entry(RemoveRecentProjectRequest { root_path: root_path.clone() })
            .expect("remove recent");

    assert_eq!(response.removed_root_path, root_path);
    assert!(response.project_files_preserved);
    assert!(response.recent_projects.is_empty());
    assert!(Path::new(&created.path).join("storywriter.project.json").exists());

    std::env::remove_var("STORYWRITER_APP_DATA_DIR");
}
