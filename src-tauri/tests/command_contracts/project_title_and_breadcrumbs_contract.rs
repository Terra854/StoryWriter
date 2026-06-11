// Locks the Tauri command contract for Project Title And Breadcrumbs and protects the payload
// shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::app_shell_project_title_and_breadcrumbs::project_title_breadcrumbs;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that project title breadcrumbs command returns display parts.
#[test]
fn project_title_breadcrumbs_command_returns_display_parts() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Command Breadcrumbs").expect("create");

    let breadcrumbs = project_title_breadcrumbs(project.path).expect("breadcrumbs");

    assert_eq!(breadcrumbs.project_name, "Command Breadcrumbs");
    assert_eq!(breadcrumbs.document_title, "Chapter 1");
}
