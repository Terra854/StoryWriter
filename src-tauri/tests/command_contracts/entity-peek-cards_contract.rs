// Locks the Tauri command contract for Entity Peek Cards and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::context_entity_peek_cards::read_entity_peek_card;
use storytelling_ai_canvas_lib::models::context_entity_peek_cards::ReadEntityPeekCardRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::{
    UpdateWorldEntryRequest, WorldFactInput,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;
use storytelling_ai_canvas_lib::services::world_store::edit_world_entries::update_world_entry;

/// Checks that entity peek card command returns entry category state and facts.
#[test]
fn entity_peek_card_command_returns_entry_category_state_and_facts() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Peek Contract").expect("create project");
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
        summary: "Bell listener.".to_string(),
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
        summary: "Bell listener.".to_string(),
        notes: "# Lyra\n\nKeeps watch at the inner gate.".to_string(),
        facts: vec![WorldFactInput {
            id: Some("fact_role".to_string()),
            predicate: "role".to_string(),
            value: "listener".to_string(),
            source: Some("manual".to_string()),
            status: Some("accepted".to_string()),
            valid_from: Some(10),
            valid_to: None,
            valid_from_order: None,
            valid_to_order: None,
            confidence: Some(1.0),
        }],
    })
    .expect("update entry");

    let response = read_entity_peek_card(ReadEntityPeekCardRequest {
        project_path: project.path,
        entry_id: entry.id,
        view_year: Some(12),
    })
    .expect("peek card");

    assert_eq!(response.card.name, "Lyra");
    assert_eq!(response.card.category_name, "Character");
    assert_eq!(response.card.status, "canon");
    assert_eq!(response.card.summary, "Bell listener.");
    assert!(response.card.current_state.contains("1 active fact"));
    assert_eq!(response.card.facts[0].predicate, "role");
    assert_eq!(response.card.facts[0].value, "listener");
    assert!(response.card.facts[0].active);
    assert!(response.card.notes_excerpt.contains("inner gate"));
}
