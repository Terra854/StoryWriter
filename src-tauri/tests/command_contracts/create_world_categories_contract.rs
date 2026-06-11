// Locks the Tauri command contract for Create World Categories and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::world_store_create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that create world category command returns updated workspace.
#[test]
fn create_world_category_command_returns_updated_workspace() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "World Project").expect("create");

    let response = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path,
        name: "Faction".to_string(),
        plural_name: Some("Factions".to_string()),
        icon_key: "shield".to_string(),
        accent_color: "#b4a4e3".to_string(),
    })
    .expect("category");

    assert_eq!(response.workspace.world_categories.len(), 1);
    assert_eq!(response.workspace.world_categories[0].name, "Faction");
}
