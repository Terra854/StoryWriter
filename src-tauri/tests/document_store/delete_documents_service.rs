// Exercises Delete Documents service behavior below the Tauri command layer.
use std::path::Path;

use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::models::document_store_delete_documents::DeleteDocumentRequest;
use storytelling_ai_canvas_lib::services::document_store::create_chapters::create_chapter;
use storytelling_ai_canvas_lib::services::document_store::delete_documents::delete_document;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that delete document removes files and repairs active document.
#[test]
fn delete_document_removes_files_and_repairs_active_document() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Delete Document Project")
        .expect("create");
    let created = create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: None,
        title: "Disposable Chapter".to_string(),
        kind: "Chapter".to_string(),
        status: "Draft".to_string(),
    })
    .expect("chapter");

    let metadata_path = Path::new(&project.path).join(&created.document.metadata_path);
    let content_path = Path::new(&project.path).join(&created.document.content_path);
    let response = delete_document(DeleteDocumentRequest {
        project_path: project.path.clone(),
        story_id: created.document.story_id.clone(),
        document_id: created.document.id.clone(),
    })
    .expect("delete");

    assert!(!metadata_path.exists());
    assert!(!content_path.exists());
    assert!(response.workspace.documents.iter().all(|document| document.id != created.document.id));
    assert_eq!(response.workspace.active_story_id.as_deref(), Some("story-main"));
    assert_eq!(response.workspace.active_document_id.as_deref(), Some("chapter-1"));
}
