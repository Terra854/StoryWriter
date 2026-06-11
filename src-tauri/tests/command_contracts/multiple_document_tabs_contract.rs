// Locks the Tauri command contract for Multiple Document Tabs and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_multiple_document_tabs::open_document_tab;
use storytelling_ai_canvas_lib::models::document_store_create_chapters::CreateChapterRequest;
use storytelling_ai_canvas_lib::models::document_store_multiple_document_tabs::MultipleDocumentTabsRequest;
use storytelling_ai_canvas_lib::services::document_store::create_chapters::create_chapter;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that open document tab command focuses requested document.
#[test]
fn open_document_tab_command_focuses_requested_document() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Tabbed Project").expect("create");
    let created = create_chapter(CreateChapterRequest {
        project_path: project.path.clone(),
        story_id: None,
        title: "Chapter 2".to_string(),
        kind: "Chapter".to_string(),
        status: "Draft".to_string(),
    })
    .expect("create chapter");

    let response = open_document_tab(MultipleDocumentTabsRequest {
        project_path: project.path,
        story_id: created.document.story_id,
        document_id: created.document.id,
    })
    .expect("open tab");

    assert_eq!(response.active_document.title, "Chapter 2");
    assert_eq!(response.open_tabs.len(), 1);
    assert_eq!(response.open_tabs[0].id, response.active_tab_id);
    assert!(response.open_tabs[0].active);
}
