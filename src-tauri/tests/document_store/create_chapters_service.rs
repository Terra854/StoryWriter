// Exercises Create Chapters service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::services::document_store::create_chapters::create_chapter;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that create chapter writes unique documents inside active story.
#[test]
fn create_chapter_writes_unique_documents_inside_active_story() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Chapter Project").expect("create");

    let first = create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: None,
        title: "Chapter 2".to_string(),
        kind: "Chapter".to_string(),
        status: "Draft".to_string(),
    })
    .expect("first chapter");
    let second = create_chapter(CreateChapterRequest {
        project_path: project.path,
        story_id: None,
        title: "Chapter 2".to_string(),
        kind: "Chapter".to_string(),
        status: "Outline".to_string(),
    })
    .expect("second chapter");

    assert_ne!(first.document.id, second.document.id);
    assert_eq!(second.document.status, "outline");
    assert_eq!(second.workspace.documents.len(), 3);
}
