// Exercises Create World Categories service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::{
    CreateWorldCategoryRequest, SaveWorldCategoriesRequest, WorldCategoryInput,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::{
    create_world_category, save_world_categories,
};

/// Checks that create world category persists category in workspace.
#[test]
fn create_world_category_persists_category_in_workspace() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "World Project").expect("create");

    let response = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Deity".to_string(),
        plural_name: Some("Deities".to_string()),
        icon_key: "sparkles".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category");

    assert_eq!(response.category.name, "Deity");
    assert_eq!(response.workspace.world_categories.len(), 1);
    assert_eq!(response.workspace.world_categories[0].plural_name, "Deities");
}

/// Checks that save world categories updates existing categories.
#[test]
fn save_world_categories_updates_existing_categories() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "World Project").expect("create");
    let created = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Location".to_string(),
        plural_name: Some("Locations".to_string()),
        icon_key: "map-pin".to_string(),
        accent_color: "#6aa9d6".to_string(),
    })
    .expect("category");

    let response = save_world_categories(SaveWorldCategoriesRequest {
        project_path: project.path,
        categories: vec![WorldCategoryInput {
            id: Some(created.category.id),
            name: "Place".to_string(),
            plural_name: "Places".to_string(),
            icon_key: "globe".to_string(),
            accent_color: "#9bd0b3".to_string(),
            default_open: Some(false),
        }],
    })
    .expect("save");

    assert_eq!(response.categories[0].name, "Place");
    assert_eq!(response.workspace.world_categories[0].icon_key, "globe");
}
