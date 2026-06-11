// Locks the Tauri command contract for Delete Documents and protects the payload shape consumed
// by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_delete_documents::delete_document;
use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::models::document_store_delete_documents::DeleteDocumentRequest;
use storytelling_ai_canvas_lib::services::document_store::create_chapters::create_chapter;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that delete document command returns workspace without deleted document.
#[test]
fn delete_document_command_returns_workspace_without_deleted_document() {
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

    let response = delete_document(DeleteDocumentRequest {
        project_path: project.path,
        story_id: created.document.story_id.clone(),
        document_id: created.document.id.clone(),
    })
    .expect("delete");

    assert!(response.workspace.documents.iter().all(|document| document.id != created.document.id));
}
