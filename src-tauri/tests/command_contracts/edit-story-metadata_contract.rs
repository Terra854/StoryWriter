// Locks the Tauri command contract for Edit Story Metadata and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::document_store_story_metadata::update_story_metadata;
use storytelling_ai_canvas_lib::models::document_store_story_metadata::UpdateStoryMetadataRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that update story metadata command returns updated workspace labels.
#[test]
fn update_story_metadata_command_returns_updated_workspace_labels() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Metadata Project")
        .expect("create project");

    let response = update_story_metadata(UpdateStoryMetadataRequest {
        project_path: project.path,
        story_id: "story-main".to_string(),
        name: "Renamed Arc".to_string(),
        kind: "Novella".to_string(),
        status: "Canon".to_string(),
        logline: "A revised premise.".to_string(),
        timeline_anchor: Some("after the flood".to_string()),
    })
    .expect("update story metadata");

    assert_eq!(response.story.name, "Renamed Arc");
    assert_eq!(response.story.kind, "novella");
    assert_eq!(response.story.status, "canon");
    assert_eq!(response.story.timeline_anchor.as_deref(), Some("after the flood"));
    assert_eq!(response.workspace.stories[0].name, "Renamed Arc");
}
