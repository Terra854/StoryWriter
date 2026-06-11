// Locks the Tauri command contract for Delete Stories and protects the payload shape consumed
// by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_delete_stories::delete_story;
use storytelling_ai_canvas_lib::models::document_store_create_stories::CreateStoryRequest;
use storytelling_ai_canvas_lib::models::document_store_delete_stories::DeleteStoryRequest;
use storytelling_ai_canvas_lib::services::document_store::create_stories::create_story;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that delete story command returns workspace without deleted story.
#[test]
fn delete_story_command_returns_workspace_without_deleted_story() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Delete Story Project").expect("create");
    let created = create_story(CreateStoryRequest {
        project_path: project.path.clone(),
        name: "Disposable Arc".to_string(),
        kind: "Novel".to_string(),
        status: "Draft".to_string(),
        timeline_anchor: None,
        logline: String::new(),
    })
    .expect("story");

    let response = delete_story(DeleteStoryRequest {
        project_path: project.path,
        story_id: created.story.id.clone(),
    })
    .expect("delete");

    assert!(response.workspace.stories.iter().all(|story| story.id != created.story.id));
}
