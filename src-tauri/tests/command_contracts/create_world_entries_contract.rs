// Locks the Tauri command contract for Create World Entries and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::world_store_create_world_entries::create_world_entry;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;

/// Checks that create world entry command returns updated workspace.
#[test]
fn create_world_entry_command_returns_updated_workspace() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "World Project").expect("create");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Location".to_string(),
        plural_name: Some("Locations".to_string()),
        icon_key: "map-pin".to_string(),
        accent_color: "#6aa9d6".to_string(),
    })
    .expect("category");

    let response = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path,
        category_id: category.category.id,
        name: "Citadel".to_string(),
        status: "canon".to_string(),
        summary: "Central fortress.".to_string(),
    })
    .expect("entry");

    assert_eq!(response.workspace.world_entries.len(), 1);
    assert_eq!(response.workspace.world_entries[0].summary, "Central fortress.");
}
