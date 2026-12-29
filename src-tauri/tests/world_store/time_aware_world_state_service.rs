// Exercises Time Aware World State service behavior below the Tauri command layer.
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
use storytelling_ai_canvas_lib::services::world_store::time_aware_world_state::time_aware_world_state;

/// Checks that resolves inferred active facts for viewed year.
#[test]
fn resolves_inferred_active_facts_for_viewed_year() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Timed Lore").expect("create");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category")
    .category;
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Lyra".to_string(),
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
        facts: vec![
            WorldFactInput {
                id: Some("fact_old_home".to_string()),
                predicate: "home".to_string(),
                value: "North Gate".to_string(),
                source: None,
                status: None,
                valid_from: Some(1200),
                valid_to: Some(1240),
                valid_from_order: None,
                valid_to_order: None,
                confidence: None,
            },
            WorldFactInput {
                id: Some("fact_current_home".to_string()),
                predicate: "home".to_string(),
                value: "Citadel".to_string(),
                source: None,
                status: None,
                valid_from: Some(1241),
                valid_to: None,
                valid_from_order: None,
                valid_to_order: None,
                confidence: None,
            },
            WorldFactInput {
                id: Some("fact_rejected_rumor".to_string()),
                predicate: "rumor".to_string(),
                value: "False trail".to_string(),
                source: None,
                status: Some("rejected".to_string()),
                valid_from: Some(1241),
                valid_to: None,
                valid_from_order: None,
                valid_to_order: None,
                confidence: None,
            },
        ],
    })
    .expect("save facts");

    let state = time_aware_world_state(TimeAwareWorldStateRequest {
        project_path: project.path,
        entry_id: entry.id,
        year: 1247,
    })
    .expect("time state");

    assert_eq!(state.active_facts.len(), 1);
    assert_eq!(state.active_facts[0].id, "fact_current_home");
    assert_eq!(state.inactive_facts.len(), 2);
    assert_eq!(state.inactive_facts[0].id, "fact_old_home");
    assert_eq!(
        state.context_facts.iter().map(|fact| fact.id.as_str()).collect::<Vec<_>>(),
        vec!["fact_old_home", "fact_current_home"]
    );
}
