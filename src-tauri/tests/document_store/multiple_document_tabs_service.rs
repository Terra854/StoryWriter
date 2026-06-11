// Exercises Multiple Document Tabs service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::models::document_store_multiple_document_tabs::MultipleDocumentTabsRequest;
use storytelling_ai_canvas_lib::services::document_store::create_chapters::create_chapter;
use storytelling_ai_canvas_lib::services::document_store::multiple_document_tabs::open_document_tab;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that multiple document tabs open and activate real documents.
#[test]
fn multiple_document_tabs_open_and_activate_real_documents() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Tabbed Project").expect("create");
    let created = create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: None,
        title: "Second Chapter".to_string(),
        kind: "Chapter".to_string(),
        status: "Draft".to_string(),
    })
    .expect("create chapter");

    let response = open_document_tab(MultipleDocumentTabsRequest {
        project_path: project.path.clone(),
        story_id: created.document.story_id,
        document_id: created.document.id,
    })
    .expect("open tab");
    let active = project_lifecycle::read_active_document(project.path)
        .expect("read active")
        .expect("active document");

    assert_eq!(active.title, "Second Chapter");
    assert_eq!(response.open_tabs[0].title, "Second Chapter");
    assert!(!response.open_tabs[0].dirty);
}

/// Checks that multiple document tabs require document identity.
#[test]
fn multiple_document_tabs_require_document_identity() {
    let result = open_document_tab(MultipleDocumentTabsRequest {
        project_path: "/tmp/missing".to_string(),
        story_id: "story-main".to_string(),
        document_id: " ".to_string(),
    });

    assert_eq!(
        result.expect_err("missing document id"),
        "Document id is required before opening a document tab."
    );
}
