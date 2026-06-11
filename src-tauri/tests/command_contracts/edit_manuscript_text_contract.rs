// Locks the Tauri command contract for Edit Manuscript Text and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_edit_manuscript_text::edit_manuscript_text;
use storytelling_ai_canvas_lib::models::document_store_edit_manuscript_text::EditManuscriptTextRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that edit manuscript text command saves content and stats.
#[test]
fn edit_manuscript_text_command_saves_content_and_stats() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Manuscript Project").expect("create");

    let response = edit_manuscript_text(EditManuscriptTextRequest {
        project_path: project.path.clone(),
        story_id: "story-main".to_string(),
        document_id: "chapter-1".to_string(),
        title: Some("Renamed Opening".to_string()),
        content: "# Opening\n\nThe page finally holds real text.".to_string(),
        revision_source: None,
        revision_summary: None,
    })
    .expect("edit manuscript");

    let reopened = project_lifecycle::read_document(&project.path, "story-main", "chapter-1")
        .expect("read saved document");

    assert_eq!(response.active_document.content, reopened.content);
    assert_eq!(response.active_document.title, "Renamed Opening");
    assert_eq!(reopened.title, "Renamed Opening");
    assert_eq!(reopened.content, "# Opening\n\nThe page finally holds real text.");
    assert_eq!(reopened.word_count, 7);
    assert_eq!(reopened.scene_count, 1);
}
