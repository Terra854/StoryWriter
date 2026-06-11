// Locks the Tauri command contract for Create Chapters and protects the payload shape consumed
// by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_create_chapters::create_chapter;
use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that create chapter command returns new active document.
#[test]
fn create_chapter_command_returns_new_active_document() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Chapter Project").expect("create");

    let response = create_chapter(CreateChapterRequest {
        project_path: project.path,
        story_id: None,
        title: "Chapter 2".to_string(),
        kind: "Chapter".to_string(),
        status: "Draft".to_string(),
    })
    .expect("chapter");

    assert_eq!(response.document.title, "Chapter 2");
    assert_eq!(
        response.workspace.active_document_id.as_deref(),
        Some(response.document.id.as_str())
    );
    assert_eq!(response.active_document.document_id, response.document.id);
}
