// Locks the Tauri command contract for Open Existing Project and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::project::{open_existing_project, save_project_document};
use storytelling_ai_canvas_lib::models::project_store_open_existing_project::OpenExistingProjectRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that open existing project returns project and workspace summary.
#[test]
fn open_existing_project_returns_project_and_workspace_summary() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Existing Project").expect("create");

    save_project_document(
        project.path.clone(),
        "story-main".to_string(),
        "chapter-1".to_string(),
        "Saved through command.".to_string(),
    )
    .expect("save");

    let response = open_existing_project(OpenExistingProjectRequest { root_path: project.path })
        .expect("open");

    assert_eq!(response.project.name, "Existing Project");
    assert_eq!(response.workspace.project_name, "Existing Project");
    assert_eq!(response.workspace.documents.len(), 1);
}
