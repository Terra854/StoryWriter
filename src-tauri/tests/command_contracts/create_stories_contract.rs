// Locks the Tauri command contract for Create Stories and protects the payload shape consumed
// by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_create_stories::create_story;
use storytelling_ai_canvas_lib::models::document_store_create_stories::CreateStoryRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that create story command returns workspace with new active story.
#[test]
fn create_story_command_returns_workspace_with_new_active_story() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Story Project").expect("create");

    let response = create_story(CreateStoryRequest {
        project_path: project.path,
        name: "Second Arc".to_string(),
        kind: "Novella".to_string(),
        status: "Outline".to_string(),
        timeline_anchor: Some("exact:1247".to_string()),
        logline: "A smaller arc.".to_string(),
    })
    .expect("story");

    assert_eq!(response.story.name, "Second Arc");
    assert_eq!(response.workspace.active_story_id.as_deref(), Some(response.story.id.as_str()));
    assert_eq!(response.active_document.title, "Chapter 1");
}
