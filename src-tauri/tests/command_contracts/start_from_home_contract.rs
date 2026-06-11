// Locks the Tauri command contract for Start From Home and protects the payload shape consumed
// by the TypeScript frontend.
use std::sync::Mutex;

use storytelling_ai_canvas_lib::cmd::project::{
    create_project, list_recent_projects, open_project, remove_recent_project,
};

/// Shares ENV LOCK across tests that need serialized access to global process state.
static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Checks that start from home commands create open list and remove recent projects.
#[test]
fn start_from_home_commands_create_open_list_and_remove_recent_projects() {
    let _guard = ENV_LOCK.lock().expect("env lock");
    let parent = tempfile::tempdir().expect("temp parent");
    let app_data = tempfile::tempdir().expect("temp app data");
    std::env::set_var("STORYWRITER_APP_DATA_DIR", app_data.path());

    let created =
        create_project("Contract Project".to_string(), parent.path().to_string_lossy().to_string())
            .expect("create project");
    assert_eq!(created.name, "Contract Project");

    let listed = list_recent_projects().expect("list recent");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name, "Contract Project");
    assert_eq!(listed[0].root_path, created.path);
    assert!(!listed[0].missing);

    let opened = open_project(created.path.clone()).expect("open project");
    assert_eq!(opened.id, created.id);
    assert_eq!(opened.name, created.name);

    let listed = remove_recent_project(created.path).expect("remove recent");
    assert!(listed.is_empty());

    std::env::remove_var("STORYWRITER_APP_DATA_DIR");
}
