// Locks the Tauri command contract for Save And Save All and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_save_and_save_all::save_all_documents;
use storytelling_ai_canvas_lib::models::document_store_save_and_save_all::{
    SaveAllDocumentInput, SaveAllDocumentsRequest,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that save all documents command persists requested documents.
#[test]
fn save_all_documents_command_persists_requested_documents() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Save Project").expect("create");

    let response = save_all_documents(SaveAllDocumentsRequest {
        project_path: project.path.clone(),
        documents: vec![SaveAllDocumentInput {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: Some("Opening".to_string()),
            content: "# Scene\n\nSaved from command.".to_string(),
        }],
    })
    .expect("save all");

    let document = project_lifecycle::read_document(&project.path, "story-main", "chapter-1")
        .expect("read document");

    assert_eq!(response.saved_count, 1);
    assert_eq!(document.title, "Opening");
    assert_eq!(document.word_count, 4);
    assert_eq!(document.scene_count, 1);
}
