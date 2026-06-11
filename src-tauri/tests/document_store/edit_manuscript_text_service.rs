// Exercises Edit Manuscript Text service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::document_store_edit_manuscript_text::EditManuscriptTextRequest;
use storytelling_ai_canvas_lib::services::document_store::edit_manuscript_text::edit_manuscript_text;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that edit manuscript text persists markdown document.
#[test]
fn edit_manuscript_text_persists_markdown_document() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Writing Project").expect("create");

    let saved = edit_manuscript_text(EditManuscriptTextRequest {
        project_path: project.path.clone(),
        story_id: "story-main".to_string(),
        document_id: "chapter-1".to_string(),
        title: None,
        content: "Line one.\n\n## Scene\n\nLine two.".to_string(),
        revision_source: None,
        revision_summary: None,
    })
    .expect("save text");

    let active = project_lifecycle::read_active_document(&project.path)
        .expect("read active")
        .expect("active document");

    assert_eq!(saved.active_document.content, active.content);
    assert_eq!(active.word_count, 5);
    assert_eq!(active.scene_count, 1);
    assert!(active.last_saved_at.is_some());
}

/// Checks that edit manuscript text requires document identity.
#[test]
fn edit_manuscript_text_requires_document_identity() {
    let result = edit_manuscript_text(EditManuscriptTextRequest {
        project_path: "/tmp/storywriter-missing".to_string(),
        story_id: "story-main".to_string(),
        document_id: " ".to_string(),
        title: None,
        content: String::new(),
        revision_source: None,
        revision_summary: None,
    });

    assert_eq!(
        result.expect_err("missing document id"),
        "Document id is required before saving manuscript text."
    );
}

/// Checks that edit manuscript text rejects blank document title.
#[test]
fn edit_manuscript_text_rejects_blank_document_title() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Writing Project").expect("create");

    let result = edit_manuscript_text(EditManuscriptTextRequest {
        project_path: project.path.clone(),
        story_id: "story-main".to_string(),
        document_id: "chapter-1".to_string(),
        title: Some(" ".to_string()),
        content: "Line one.".to_string(),
        revision_source: None,
        revision_summary: None,
    });

    assert_eq!(
        result.expect_err("blank document title"),
        "Document title is required before saving manuscript text."
    );
}
