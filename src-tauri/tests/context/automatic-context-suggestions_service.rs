// Exercises Automatic Context Suggestions service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::context_automatic_suggestions::AutomaticContextSuggestionsRequest;
use storytelling_ai_canvas_lib::models::context_pin_context_entries::SetContextEntryPinRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::UpdateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::context::automatic_suggestions::suggest_automatic_context_entries;
use storytelling_ai_canvas_lib::services::context::pin_context_entries::set_context_entry_pin;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;
use storytelling_ai_canvas_lib::services::world_store::edit_world_entries::update_world_entry;

/// Checks that automatic context suggestions use aliases and exclude pinned or ignored entries.
#[test]
fn automatic_context_suggestions_use_aliases_and_exclude_pinned_or_ignored_entries() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Suggestion Service").expect("create");
    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Character".to_string(),
        plural_name: Some("Characters".to_string()),
        icon_key: "user".to_string(),
        accent_color: "#d8a76f".to_string(),
    })
    .expect("category")
    .category;
    let lyra = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Lyra".to_string(),
        status: "canon".to_string(),
        summary: "Bell listener.".to_string(),
    })
    .expect("entry")
    .entry;
    let citadel = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Citadel".to_string(),
        status: "canon".to_string(),
        summary: "Broken spires.".to_string(),
    })
    .expect("entry")
    .entry;
    let vex = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.id.clone(),
        name: "Vex".to_string(),
        status: "canon".to_string(),
        summary: "Watcher.".to_string(),
    })
    .expect("entry")
    .entry;
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: lyra.id.clone(),
        category_id: category.id,
        name: lyra.name.clone(),
        aliases: vec!["Bell listener".to_string()],
        status: "canon".to_string(),
        summary: lyra.summary.clone(),
        notes: "Lyra keeps watch.".to_string(),
        facts: Vec::new(),
    })
    .expect("alias");
    set_context_entry_pin(SetContextEntryPinRequest {
        project_path: project.path.clone(),
        entry_id: vex.id,
        pinned: true,
    })
    .expect("pin");

    let response = suggest_automatic_context_entries(AutomaticContextSuggestionsRequest {
        project_path: project.path,
        active_text: "The Bell listener returns to the Citadel. Vex waits nearby.".to_string(),
        selection_text: "Citadel".to_string(),
        question: String::new(),
        ignored_entry_ids: vec![citadel.id],
    })
    .expect("suggestions");

    assert_eq!(response.suggestions.len(), 1);
    assert_eq!(response.suggestions[0].candidate.id, lyra.id);
    assert_eq!(response.suggestions[0].matched_labels, vec!["Bell listener".to_string()]);
    assert!(!response.context_candidates.iter().any(|candidate| candidate.title == "Vex"));
}
