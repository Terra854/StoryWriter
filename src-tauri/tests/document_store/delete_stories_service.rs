// Exercises Delete Stories service behavior below the Tauri command layer.
use std::path::Path;

use storytelling_ai_canvas_lib::models::document_store_create_stories::CreateStoryRequest;
use storytelling_ai_canvas_lib::models::document_store_delete_stories::DeleteStoryRequest;
use storytelling_ai_canvas_lib::services::document_store::create_stories::create_story;
use storytelling_ai_canvas_lib::services::document_store::delete_stories::delete_story;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that delete story removes story files and repairs active workspace.
#[test]
fn delete_story_removes_story_files_and_repairs_active_workspace() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Delete Story Project").expect("create");
    let second = create_story(CreateStoryRequest {
        project_path: project.path.clone(),
        name: "Second Arc".to_string(),
        kind: "Novel".to_string(),
        status: "Draft".to_string(),
        timeline_anchor: None,
        logline: String::new(),
    })
    .expect("second story");

    let response = delete_story(DeleteStoryRequest {
        project_path: project.path.clone(),
        story_id: second.story.id.clone(),
    })
    .expect("delete story");

    assert!(!Path::new(&project.path).join("stories").join(&second.story.id).exists());
    assert!(response.workspace.stories.iter().all(|story| story.id != second.story.id));
    assert!(response
        .workspace
        .documents
        .iter()
        .all(|document| document.story_id != second.story.id));
    assert_eq!(response.workspace.active_story_id.as_deref(), Some("story-main"));
    assert_eq!(response.workspace.active_document_id.as_deref(), Some("chapter-1"));
}
