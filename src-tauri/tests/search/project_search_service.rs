// Exercises Project Search service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::search_result::{SearchFilters, SearchQueryRequest};
use storytelling_ai_canvas_lib::models::world_store_create_world_categories::CreateWorldCategoryRequest;
use storytelling_ai_canvas_lib::models::world_store_create_world_entries::CreateWorldEntryRequest;
use storytelling_ai_canvas_lib::models::world_store_edit_world_entries::UpdateWorldEntryRequest;
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;
use storytelling_ai_canvas_lib::services::search::index::{search_filter_options, search_project};
use storytelling_ai_canvas_lib::services::world_store::create_world_categories::create_world_category;
use storytelling_ai_canvas_lib::services::world_store::create_world_entries::create_world_entry;
use storytelling_ai_canvas_lib::services::world_store::edit_world_entries::update_world_entry;

/// Checks that project search finds manuscript and world entry matches.
#[test]
fn project_search_finds_manuscript_and_world_entry_matches() {
    let fixture = build_search_fixture();

    let response = search_project(SearchQueryRequest {
        project_path: fixture.project_path.clone(),
        query: "glass bridge".to_string(),
        filters: SearchFilters::default(),
        limit: Some(10),
        loaded_documents: Vec::new(),
    })
    .expect("search");

    assert_eq!(response.result_count, 2);
    assert!(response.results.iter().any(|result| {
        result.target_type == "manuscript"
            && result.title == "Chapter 1"
            && result.snippet.contains("glass bridge")
            && !result.snippet.contains("**")
    }));
    assert!(response.results.iter().any(|result| {
        result.target_type == "world_entry"
            && result.title == "Bridge Memory"
            && result.snippet.contains("glass bridge")
            && !result.snippet.contains("[glass bridge]")
    }));
}

/// Checks that project search filters by content type and category.
#[test]
fn project_search_filters_by_content_type_and_category() {
    let fixture = build_search_fixture();

    let response = search_project(SearchQueryRequest {
        project_path: fixture.project_path.clone(),
        query: "glass bridge".to_string(),
        filters: SearchFilters {
            content_types: vec!["world_entry".to_string()],
            story_ids: Vec::new(),
            category_ids: vec![fixture.category_id.clone()],
            statuses: vec!["canon".to_string()],
        },
        limit: Some(10),
        loaded_documents: Vec::new(),
    })
    .expect("search");

    assert_eq!(response.result_count, 1);
    assert_eq!(response.results[0].target_type, "world_entry");
    assert_eq!(response.results[0].category_id.as_deref(), Some(fixture.category_id.as_str()));

    let options = search_filter_options(
        storytelling_ai_canvas_lib::models::search_result::SearchFilterOptionsRequest {
            project_path: fixture.project_path,
        },
    )
    .expect("filters");
    assert!(options.content_types.iter().any(|option| option.id == "manuscript"));
    assert!(options.categories.iter().any(|option| option.id == fixture.category_id));
    assert!(options.statuses.iter().any(|option| option.id == "canon"));
}

/// Checks that project search story filter excludes world entries.
#[test]
fn project_search_story_filter_excludes_world_entries() {
    let fixture = build_search_fixture();

    let response = search_project(SearchQueryRequest {
        project_path: fixture.project_path,
        query: "glass bridge".to_string(),
        filters: SearchFilters {
            content_types: Vec::new(),
            story_ids: vec!["story-main".to_string()],
            category_ids: Vec::new(),
            statuses: Vec::new(),
        },
        limit: Some(10),
        loaded_documents: Vec::new(),
    })
    .expect("search");

    assert_eq!(response.result_count, 1);
    assert_eq!(response.results[0].target_type, "manuscript");
    assert_eq!(response.results[0].story_id.as_deref(), Some("story-main"));
}

/// Checks that project search category filter excludes manuscripts.
#[test]
fn project_search_category_filter_excludes_manuscripts() {
    let fixture = build_search_fixture();

    let response = search_project(SearchQueryRequest {
        project_path: fixture.project_path.clone(),
        query: "glass bridge".to_string(),
        filters: SearchFilters {
            content_types: Vec::new(),
            story_ids: Vec::new(),
            category_ids: vec![fixture.category_id.clone()],
            statuses: Vec::new(),
        },
        limit: Some(10),
        loaded_documents: Vec::new(),
    })
    .expect("search");

    assert_eq!(response.result_count, 1);
    assert_eq!(response.results[0].target_type, "world_entry");
    assert_eq!(response.results[0].category_id.as_deref(), Some(fixture.category_id.as_str()));
}

/// Carries Search Fixture data across the Project search service backend boundary.
struct SearchFixture {
    _parent: tempfile::TempDir,
    project_path: String,
    category_id: String,
}

/// Builds a searchable project fixture with manuscript and world entries.
fn build_search_fixture() -> SearchFixture {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Search Project").expect("create");
    project_lifecycle::save_document_with_title_without_revision(
        &project.path,
        "story-main",
        "chapter-1",
        "Mara crossed the **glass bridge** before dawn.\n\nThe city waited below.",
        Some("Chapter 1"),
    )
    .expect("save manuscript");

    let category = create_world_category(CreateWorldCategoryRequest {
        project_path: project.path.clone(),
        name: "Location".to_string(),
        plural_name: Some("Locations".to_string()),
        icon_key: "map-pin".to_string(),
        accent_color: "#6aa9d6".to_string(),
    })
    .expect("category");
    let entry = create_world_entry(CreateWorldEntryRequest {
        project_path: project.path.clone(),
        category_id: category.category.id.clone(),
        name: "Bridge Memory".to_string(),
        status: "canon".to_string(),
        summary: "A remembered crossing.".to_string(),
    })
    .expect("entry");
    update_world_entry(UpdateWorldEntryRequest {
        project_path: project.path.clone(),
        entry_id: entry.entry.id,
        category_id: category.category.id.clone(),
        name: "Bridge Memory".to_string(),
        aliases: Vec::new(),
        status: "canon".to_string(),
        summary: "A remembered crossing.".to_string(),
        notes: "The [glass bridge](world-entry:bridge) marks the point where the flood bell rang."
            .to_string(),
        facts: Vec::new(),
    })
    .expect("world entry notes");

    SearchFixture { _parent: parent, project_path: project.path, category_id: category.category.id }
}
