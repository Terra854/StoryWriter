// Locks the Tauri command contract for Delete World Entries and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::world_store_delete_world_entries::delete_world_entry;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_delete_world_entries::DeleteWorldEntryRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

/// Checks that delete world entry command returns workspace without entry.
#[test]
fn delete_world_entry_command_returns_workspace_without_entry() {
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
    let created = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.category.id,
        name: "Temporary Location".to_string(),
        status: "draft".to_string(),
        summary: String::new(),
    })
    .expect("entry");

    let response = delete_world_entry(DeleteWorldEntryRequest {
        project_path: project.path,
        entry_id: created.entry.id.clone(),
    })
    .expect("delete");

    assert!(response.workspace.world_entries.iter().all(|entry| entry.id != created.entry.id));
}
