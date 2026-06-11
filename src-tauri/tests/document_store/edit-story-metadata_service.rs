// Exercises Edit Story Metadata service behavior below the Tauri command layer.
use std::fs;

use storytelling_ai_canvas_lib::models::document_store_story_metadata::UpdateStoryMetadataRequest;
use storytelling_ai_canvas_lib::models::story::Story;
use storytelling_ai_canvas_lib::services::document_store::story_metadata::update_story_metadata;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that update story metadata persists story json without changing story id.
#[test]
fn update_story_metadata_persists_story_json_without_changing_story_id() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Metadata Project")
        .expect("create project");

    let response = update_story_metadata(UpdateStoryMetadataRequest {
        project_path: project.path.clone(),
        story_id: "story-main".to_string(),
        name: "Renamed Arc".to_string(),
        kind: "Short Story".to_string(),
        status: "Outline".to_string(),
        logline: "A revised premise.".to_string(),
        timeline_anchor: Some("".to_string()),
    })
    .expect("update story metadata");

    let story_path = format!("{}/stories/story-main/story.json", project.path);
    let stored: Story = serde_json::from_str(&fs::read_to_string(story_path).expect("story json"))
        .expect("story metadata");

    assert_eq!(response.story.id, "story-main");
    assert_eq!(stored.id, "story-main");
    assert_eq!(stored.name, "Renamed Arc");
    assert_eq!(stored.kind, "short story");
    assert_eq!(stored.status, "outline");
    assert_eq!(stored.logline, "A revised premise.");
    assert_eq!(stored.timeline_anchor, None);
}

/// Checks that update story metadata rejects blank title.
#[test]
fn update_story_metadata_rejects_blank_title() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Metadata Project")
        .expect("create project");

    let error = update_story_metadata(UpdateStoryMetadataRequest {
        project_path: project.path,
        story_id: "story-main".to_string(),
        name: "   ".to_string(),
        kind: "Novel".to_string(),
        status: "Draft".to_string(),
        logline: String::new(),
        timeline_anchor: None,
    })
    .expect_err("blank story title should be rejected");

    assert!(error.contains("Story title is required"));
}
