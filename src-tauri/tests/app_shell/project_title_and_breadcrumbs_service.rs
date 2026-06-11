// Exercises Project Title And Breadcrumbs service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::services::app_shell::project_title::title_breadcrumbs;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that title breadcrumbs reflect active project story and document.
#[test]
fn title_breadcrumbs_reflect_active_project_story_and_document() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Breadcrumb Project").expect("create");

    let breadcrumbs = title_breadcrumbs(&project.path).expect("breadcrumbs");

    assert_eq!(breadcrumbs.app_name, "StoryWriter");
    assert_eq!(breadcrumbs.project_name, "Breadcrumb Project");
    assert_eq!(breadcrumbs.story_name, "Breadcrumb Project");
    assert_eq!(breadcrumbs.document_title, "Chapter 1");
}
