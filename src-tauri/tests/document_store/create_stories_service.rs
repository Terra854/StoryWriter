// Exercises Create Stories service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::document_store_create_stories::CreateStoryRequest;
use storytelling_ai_canvas_lib::services::document_store::create_stories::create_story;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that create story writes story metadata and avoids id collisions.
#[test]
fn create_story_writes_story_metadata_and_avoids_id_collisions() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Story Project").expect("create");

    let first = create_story(CreateStoryRequest {
        project_path: project.path.clone(),
        name: "Shared Title".to_string(),
        kind: "Novel".to_string(),
        status: "Draft".to_string(),
        timeline_anchor: Some("relative:founding:+2".to_string()),
        logline: "First logline.".to_string(),
    })
    .expect("first story");
    let second = create_story(CreateStoryRequest {
        project_path: project.path,
        name: "Shared Title".to_string(),
        kind: "Short Story".to_string(),
        status: "Outline".to_string(),
        timeline_anchor: None,
        logline: "Second logline.".to_string(),
    })
    .expect("second story");

    assert_ne!(first.story.id, second.story.id);
    assert_eq!(first.active_document.document_id, "chapter-1");
    assert_eq!(second.active_document.document_id, "chapter-1");
    assert_eq!(first.active_document.title, "Chapter 1");
    assert_eq!(second.active_document.title, "Chapter 1");
    assert_eq!(first.story.timeline_anchor.as_deref(), Some("relative:founding:+2"));
    assert_eq!(second.story.kind, "short story");
    assert_eq!(second.workspace.stories.len(), 3);
}

/// Checks that focus document uses story and document id together.
#[test]
fn focus_document_uses_story_and_document_id_together() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Story Project").expect("create");
    let project_path = project.path.clone();

    let second = create_story(CreateStoryRequest {
        project_path: project.path,
        name: "Second Arc".to_string(),
        kind: "Novel".to_string(),
        status: "Draft".to_string(),
        timeline_anchor: None,
        logline: String::new(),
    })
    .expect("second story");

    assert_eq!(second.active_document.story_id, second.story.id);
    assert_eq!(second.active_document.document_id, "chapter-1");

    let focused =
        project_lifecycle::focus_document(&project_path, "story-main", "chapter-1").expect("focus");
    let workspace = project_lifecycle::read_workspace(&project_path).expect("workspace");

    assert_eq!(focused.story_id, "story-main");
    assert_eq!(focused.document_id, "chapter-1");
    assert_eq!(workspace.active_story_id.as_deref(), Some("story-main"));
    assert_eq!(workspace.active_document_id.as_deref(), Some("chapter-1"));
}
