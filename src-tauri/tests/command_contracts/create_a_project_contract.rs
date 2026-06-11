// Locks the Tauri command contract for Create A Project and protects the payload shape consumed
// by the TypeScript frontend.
use std::sync::Mutex;

use storytelling_ai_canvas_lib::cmd::project::{
    create_project_from_home, get_workspace_summary, read_active_document,
};
use storytelling_ai_canvas_lib::models::project_store_create_a_project::CreateProjectRequest;

/// Shares ENV LOCK across tests that need serialized access to global process state.
static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Checks that create project from home returns project with workspace files.
#[test]
fn create_project_from_home_returns_project_with_workspace_files() {
    let _guard = ENV_LOCK.lock().expect("env lock");
    let parent = tempfile::tempdir().expect("temp parent");
    let app_data = tempfile::tempdir().expect("temp app data");
    std::env::set_var("STORYWRITER_APP_DATA_DIR", app_data.path());

    let response = create_project_from_home(CreateProjectRequest {
        name: "Command Project".to_string(),
        parent_path: parent.path().to_string_lossy().to_string(),
    })
    .expect("create");
    let workspace = get_workspace_summary(response.project.path.clone()).expect("workspace");
    let active =
        read_active_document(response.project.path).expect("document").expect("active document");

    assert_eq!(response.project.name, "Command Project");
    assert_eq!(workspace.documents.len(), 1);
    assert_eq!(active.document_id, "chapter-1");

    std::env::remove_var("STORYWRITER_APP_DATA_DIR");
}
