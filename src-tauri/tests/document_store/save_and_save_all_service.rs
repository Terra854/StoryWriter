// Exercises Save And Save All service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::models::document_store_save_and_save_all::{
    SaveAllDocumentInput, SaveAllDocumentsRequest,
};
use storytelling_ai_canvas_lib::services::document_store::create_chapters::create_chapter;
use storytelling_ai_canvas_lib::services::document_store::save_and_save_all::save_all_documents;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that save all documents persists multiple dirty documents.
#[test]
fn save_all_documents_persists_multiple_dirty_documents() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Save Project").expect("create");
    let chapter_two = create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: None,
        title: "Chapter 2".to_string(),
        kind: "Chapter".to_string(),
        status: "Draft".to_string(),
    })
    .expect("create chapter");

    let response = save_all_documents(SaveAllDocumentsRequest {
        project_path: project.path.clone(),
        documents: vec![
            SaveAllDocumentInput {
                story_id: "story-main".to_string(),
                document_id: "chapter-1".to_string(),
                title: Some("Opening".to_string()),
                content: "One document changed.".to_string(),
            },
            SaveAllDocumentInput {
                story_id: chapter_two.document.story_id,
                document_id: chapter_two.document.id,
                title: Some("Second".to_string()),
                content: "Second document changed.".to_string(),
            },
        ],
    })
    .expect("save all");

    assert_eq!(response.saved_count, 2);
    assert!(response.saved_documents.iter().all(|document| document.last_saved_at.is_some()));
}

/// Checks that save all documents requires document identity.
#[test]
fn save_all_documents_requires_document_identity() {
    let result = save_all_documents(SaveAllDocumentsRequest {
        project_path: "/tmp/missing".to_string(),
        documents: vec![SaveAllDocumentInput {
            story_id: " ".to_string(),
            document_id: "chapter-1".to_string(),
            title: None,
            content: String::new(),
        }],
    });

    assert_eq!(
        result.expect_err("missing story id"),
        "Story id is required before saving all documents."
    );
}
