// Locks the Tauri command contract for Time Aware World State and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::world_store_time_aware_world_state::time_aware_world_state;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::{
    UpdateWorldEntryRequest, WorldFactInput,
};
use storytelling_ai_canvas_lib::models::world_store_time_aware_world_state::TimeAwareWorldStateRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;
use storytelling_ai_canvas_lib::services::world_store::edit_world_entries::update_world_entry;

/// Checks that time aware world state command returns inferred active and inactive facts.
#[test]
fn time_aware_world_state_command_returns_inferred_active_and_inactive_facts() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Timed Contract").expect("create");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Location".to_string(),
        plural_name: Some("Locations".to_string()),
        icon_key: "globe".to_string(),
        accent_color: "#8bd5ca".to_string(),
    })
    .expect("category")
    .category;
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Citadel".to_string(),
        status: "draft".to_string(),
        summary: String::new(),
    })
    .expect("entry")
    .entry;

    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        category_id: category.id,
        name: entry.name,
        aliases: vec![],
        status: "canon".to_string(),
        summary: String::new(),
        notes: String::new(),
        facts: vec![WorldFactInput {
            id: Some("fact_status".to_string()),
            predicate: "status".to_string(),
            value: "rebuilt".to_string(),
            source: None,
            status: None,
            valid_from: Some(1247),
            valid_to: None,
            valid_from_order: None,
            valid_to_order: None,
            confidence: None,
        }],
    })
    .expect("save facts");

    let response = time_aware_world_state(TimeAwareWorldStateRequest {
        project_path: project.path,
        entry_id: entry.id,
        year: 1247,
    })
    .expect("command");

    assert_eq!(response.year, 1247);
    assert_eq!(response.active_facts[0].value, "rebuilt");
    assert_eq!(response.context_facts[0].value, "rebuilt");
}
