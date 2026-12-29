// Exercises Entity Peek Cards service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::context_entity_peek_cards::ReadEntityPeekCardRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::{
    UpdateWorldEntryRequest, WorldFactInput,
};
use storytelling_ai_canvas_lib::services::context::entity_peek_cards::read_entity_peek_card;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;
use storytelling_ai_canvas_lib::services::world_store::edit_world_entries::update_world_entry;

/// Checks that entity peek card prioritizes active facts for selected year.
#[test]
fn entity_peek_card_prioritizes_active_facts_for_selected_year() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Peek Service").expect("create project");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Location".to_string(),
        plural_name: Some("Locations".to_string()),
        icon_key: "map-pin".to_string(),
        accent_color: "#8bb8d8".to_string(),
    })
    .expect("category")
    .category;
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Citadel".to_string(),
        status: "draft".to_string(),
        summary: "Old fortress.".to_string(),
    })
    .expect("entry")
    .entry;
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        category_id: category.id,
        name: entry.name,
        aliases: Vec::new(),
        status: "canon".to_string(),
        summary: "Old fortress.".to_string(),
        notes: "The Citadel overlooks the lower city.".to_string(),
        facts: vec![
            WorldFactInput {
                id: Some("fact_old".to_string()),
                predicate: "state".to_string(),
                value: "ruined".to_string(),
                source: Some("inferred".to_string()),
                status: Some("accepted".to_string()),
                valid_from: Some(1),
                valid_to: Some(5),
                valid_from_order: None,
                valid_to_order: None,
                confidence: Some(1.0),
            },
            WorldFactInput {
                id: Some("fact_now".to_string()),
                predicate: "state".to_string(),
                value: "occupied".to_string(),
                source: Some("inferred".to_string()),
                status: Some("accepted".to_string()),
                valid_from: Some(6),
                valid_to: None,
                valid_from_order: None,
                valid_to_order: None,
                confidence: Some(1.0),
            },
        ],
    })
    .expect("update entry");

    let response = read_entity_peek_card(ReadEntityPeekCardRequest {
        project_path: project.path,
        entry_id: entry.id,
        view_year: Some(7),
    })
    .expect("peek card");

    assert_eq!(response.card.category_icon, "map-pin");
    assert_eq!(response.card.facts[0].id, "fact_now");
    assert!(response.card.facts[0].active);
    assert_eq!(response.card.facts[1].id, "fact_old");
    assert!(!response.card.facts[1].active);
}
