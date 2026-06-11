// Locks the Tauri command contract for Project Tree Navigation and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_project_tree_navigation::project_tree_navigation;
use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::models::document_store_project_tree_navigation::ProjectTreeNavigationRequest;
use storytelling_ai_canvas_lib::services::document_store::create_chapters::create_chapter;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that project tree navigation command returns real story documents.
#[test]
fn project_tree_navigation_command_returns_real_story_documents() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Tree Project").expect("create");
    create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: None,
        title: "Chapter 2".to_string(),
        kind: "Chapter".to_string(),
        status: "Draft".to_string(),
    })
    .expect("create chapter");

    let response =
        project_tree_navigation(ProjectTreeNavigationRequest { project_path: project.path })
            .expect("tree");

    assert_eq!(response.stories.len(), 1);
    assert_eq!(response.document_count, 2);
    assert_eq!(response.stories[0].documents.len(), 2);
    assert!(response.stories[0].documents.iter().any(|document| document.title == "Chapter 2"));
}
