// Guards Search performance budgets with deterministic fixture projects.
use std::time::{Duration, Instant};

use storytelling_ai_canvas_lib::models::search_result::{SearchFilters, SearchQueryRequest};
use storytelling_ai_canvas_lib::services::search::index::search_project;

/// Includes performance guard tests for Performance Helpers.
#[path = "../support/performance_helpers.rs"]
mod performance_helpers;

/// Checks that searches hundred chapters and thousand world entries under plan threshold.
#[test]
fn searches_hundred_chapters_and_thousand_world_entries_under_plan_threshold() {
    let query = "silver needle benchmark";
    let fixture =
        performance_helpers::create_benchmark_project("Search Performance", 100, 1_000, query);

    let started = Instant::now();
    let response = search_project(SearchQueryRequest {
        project_path: fixture.project_path,
        query: query.to_string(),
        filters: SearchFilters::default(),
        limit: Some(20),
        loaded_documents: Vec::new(),
    })
    .expect("search project");
    performance_helpers::assert_elapsed("project search", started, Duration::from_secs(5));

    assert!(response.result_count >= 2);
    assert!(response.results.iter().any(|result| result.target_type == "manuscript"));
    assert!(response.results.iter().any(|result| result.target_type == "world_entry"));
}
