// Exercises Delete World Entries service behavior below the Tauri command layer.
use std::fs;
use std::path::Path;

use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_delete_world_entries::DeleteWorldEntryRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;
use storytelling_ai_canvas_lib::services::world_store::delete_world_entries::delete_world_entry;

/// Checks that delete world entry removes entry notes and facts.
#[test]
fn delete_world_entry_removes_entry_notes_and_facts() {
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
    let created = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.category.id,
        name: "Temporary Character".to_string(),
        status: "draft".to_string(),
        summary: String::new(),
    })
    .expect("entry");
    let entry_path = Path::new(&project.path)
        .join("world")
        .join("entries")
        .join(format!("{}.json", created.entry.id));
    let notes_path = Path::new(&project.path).join(&created.entry.notes_path);
    let facts_path = Path::new(&project.path)
        .join("world")
        .join("entries")
        .join(format!("{}.facts.jsonl", created.entry.id));
    fs::write(&facts_path, "{\"id\":\"fact-1\"}\n").expect("facts");

    let response = delete_world_entry(DeleteWorldEntryRequest {
        project_path: project.path,
        entry_id: created.entry.id.clone(),
    })
    .expect("delete entry");

    assert!(!entry_path.exists());
    assert!(!notes_path.exists());
    assert!(!facts_path.exists());
    assert!(response.workspace.world_entries.iter().all(|entry| entry.id != created.entry.id));
}
