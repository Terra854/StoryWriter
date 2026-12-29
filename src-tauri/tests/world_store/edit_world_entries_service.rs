// Exercises Edit World Entries service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::{
    ReadWorldEntryRequest, UpdateWorldEntryRequest, WorldFactInput,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;
use storytelling_ai_canvas_lib::services::world_store::edit_world_entries::{
    read_world_entry, update_world_entry,
};

/// Checks that world entry updates preserve secondary inferred facts.
#[test]
fn world_entry_updates_preserve_secondary_inferred_facts() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project = project_lifecycle::create_project(parent.path(), "Lore Project").expect("create");
    let character = create_world_category(CreateWorldCategoryRequest {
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
        category_id: character.id.clone(),
        name: "Vex".to_string(),
        status: "draft".to_string(),
        summary: "".to_string(),
    })
    .expect("entry")
    .entry;

    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.id.clone(),
        category_id: character.id,
        name: "Vex of the Gate".to_string(),
        aliases: vec!["Vex".to_string(), "Vex".to_string(), " ".to_string()],
        status: "canon".to_string(),
        summary: "Keeps the inner gate.".to_string(),
        notes: "# Vex\n\nCarries the old keys.".to_string(),
        facts: vec![WorldFactInput {
            id: Some("fact_gate".to_string()),
            predicate: "keeps".to_string(),
            value: "inner gate".to_string(),
            source: None,
            status: None,
            valid_from: Some(1240),
            valid_to: None,
            valid_from_order: None,
            valid_to_order: None,
            confidence: None,
        }],
    })
    .expect("save");

    let reopened =
        read_world_entry(ReadWorldEntryRequest { project_path: project.path, entry_id: entry.id })
            .expect("read");

    assert_eq!(reopened.entry.name, "Vex of the Gate");
    assert_eq!(reopened.entry.aliases, vec!["Vex"]);
    assert_eq!(reopened.entry.status, "canon");
    assert!(reopened.notes.contains("old keys"));
    assert_eq!(reopened.facts.len(), 1);
    assert_eq!(reopened.facts[0].id, "fact_gate");
    assert_eq!(reopened.facts[0].source, "inferred");
}
