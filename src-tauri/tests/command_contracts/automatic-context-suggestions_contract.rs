// Locks the Tauri command contract for Automatic Context Suggestions and protects the payload
// shape consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::context_automatic_suggestions::suggest_automatic_context_entries;
use storytelling_ai_canvas_lib::models::context_automatic_suggestions::AutomaticContextSuggestionsRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;

/// Checks that automatic context suggestions command returns mentioned world entries.
#[test]
fn automatic_context_suggestions_command_returns_mentioned_world_entries() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Suggestion Contract").expect("create");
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
        category_id: category.id,
        name: "Yuzuki Akiyama".to_string(),
        status: "canon".to_string(),
        summary: "Sunlit ballerina.".to_string(),
    })
    .expect("entry")
    .entry;

    let response = suggest_automatic_context_entries(AutomaticContextSuggestionsRequest {
        project_path: project.path,
        active_text: "Yuzuki Akiyama crosses the stage at noon.".to_string(),
        selection_text: String::new(),
        question: String::new(),
        ignored_entry_ids: Vec::new(),
    })
    .expect("suggestions");

    assert_eq!(response.suggestions.len(), 1);
    assert_eq!(response.suggestions[0].candidate.id, entry.id);
    assert_eq!(response.suggestions[0].candidate.source, "automatic");
    assert_eq!(response.context_candidates[0].inclusion, "selected");
}
