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

/// Exercise the occurrence search and evidence validation actually used by the sidebar.
/// Timings are observations, while provenance and cache equivalence are CI requirements.
#[test]
fn story_memory_reuses_saved_fields_and_validates_current_evidence() {
    use storytelling_ai_canvas_lib::{
        models::search_result::{StoryMemoryRequest, ValidateStoryEvidenceRequest},
        services::search::memory::{search_story_memory, validate_story_evidence},
    };
    let query = "needle in the story";
    let fixture = performance_helpers::create_benchmark_project("Story Memory", 100, 1000, query);
    let request = StoryMemoryRequest {
        project_path: fixture.project_path.clone(),
        query: query.into(),
        page: 1,
        page_size: 20,
        ..Default::default()
    };
    let first = performance_helpers::observe("first occurrence search", || {
        search_story_memory(request.clone()).unwrap()
    });
    let repeat = performance_helpers::observe("repeat occurrence search", || {
        search_story_memory(request).unwrap()
    });
    assert!(first.total >= 2 && repeat.coverage.failed.is_empty());
    assert_eq!(first.total, repeat.total);
    assert_eq!(
        serde_json::to_value(first.results).unwrap(),
        serde_json::to_value(&repeat.results).unwrap()
    );
    assert!(repeat.coverage.reused > 0);
    let validation = performance_helpers::observe("validate search evidence", || {
        validate_story_evidence(ValidateStoryEvidenceRequest {
            project_path: fixture.project_path.clone(),
            anchors: repeat.results.into_iter().map(|hit| hit.anchor).collect(),
            ..Default::default()
        })
        .unwrap()
    });
    assert!(validation.results.iter().all(|row| row.status == "current"));
}
