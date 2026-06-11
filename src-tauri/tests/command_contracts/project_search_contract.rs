// Locks the Tauri command contract for Project Search and protects the payload shape consumed
// by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::search::{search_filters, search_project};
use storytelling_ai_canvas_lib::models::search_result::{
    SearchFilterOptionsRequest, SearchFilters, SearchLoadedDocument, SearchQueryRequest,
};
use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Checks that project search command uses open document snapshot when available.
#[test]
fn project_search_command_uses_open_document_snapshot_when_available() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Search Command Project").expect("create");
    project_lifecycle::save_document_with_title_without_revision(
        &project.path,
        "story-main",
        "chapter-1",
        "Saved disk content only.",
        Some("Chapter 1"),
    )
    .expect("save manuscript");

    let response = search_project(SearchQueryRequest {
        project_path: project.path.clone(),
        query: "unsaved comet".to_string(),
        filters: SearchFilters::default(),
        limit: Some(10),
        loaded_documents: vec![SearchLoadedDocument {
            story_id: "story-main".to_string(),
            document_id: "chapter-1".to_string(),
            title: "Chapter 1".to_string(),
            content: "The unsaved comet crosses the page before saving.".to_string(),
            target_type: Some("manuscript".to_string()),
        }],
    })
    .expect("search command");

    assert_eq!(response.result_count, 1);
    assert!(response.results[0].is_open_editor_version);
    assert!(response.results[0].snippet.contains("unsaved comet"));
}

/// Checks that project search filters command returns available filter groups.
#[test]
fn project_search_filters_command_returns_available_filter_groups() {
    let parent = tempfile::tempdir().expect("temp parent");
    let project =
        project_lifecycle::create_project(parent.path(), "Search Filters Project").expect("create");

    let response = search_filters(SearchFilterOptionsRequest { project_path: project.path })
        .expect("filters command");

    assert!(response.content_types.iter().any(|option| option.id == "manuscript"));
    assert!(response.stories.iter().any(|option| option.id == "story-main"));
    assert!(response.statuses.iter().any(|option| option.id == "draft"));
}
