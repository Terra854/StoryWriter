// Exercises Create World Entries service behavior below the Tauri command layer.
use std::fs;

use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

/// Checks that create world entry persists entry in workspace.
#[test]
fn create_world_entry_persists_entry_in_workspace() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "World Project").expect("create");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category");

    let response = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.category.id.clone(),
        name: "Lyra".to_string(),
        status: "draft".to_string(),
        summary: "Bell listener.".to_string(),
    })
    .expect("entry");

    assert_eq!(response.entry.category_id, category.category.id);
    assert_eq!(response.workspace.world_entries.len(), 1);
    assert_eq!(response.workspace.world_entries[0].name, "Lyra");
    let notes = fs::read_to_string(format!("{}/{}", project.path, response.entry.notes_path))
        .expect("entry notes");
    assert_eq!(notes, "");
}
