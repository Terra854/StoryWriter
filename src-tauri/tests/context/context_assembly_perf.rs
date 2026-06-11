// Guards Context Assembly performance budgets with deterministic fixture projects.
use std::time::{Duration, Instant};

use storytelling_ai_canvas_lib::models::ai_harness_context_assembly::ContextAssemblyRequest;
use storytelling_ai_canvas_lib::services::ai_harness::context_assembly::assemble_context_from_worldbuilding;

/// Includes performance guard tests for Performance Helpers.
#[path = "../support/performance_helpers.rs"]
mod performance_helpers;

/// Checks that assembles context for large project under plan threshold.
#[test]
fn assembles_context_for_large_project_under_plan_threshold() {
    let query = "context needle benchmark";
    let fixture =
        performance_helpers::create_benchmark_project("Context Performance", 100, 1_000, query);

    let started = Instant::now();
    let response = assemble_context_from_worldbuilding(ContextAssemblyRequest {
        project_path: fixture.project_path,
        workflow: Some("assistant_chat".to_string()),
        story_id: Some(performance_helpers::STORY_ID.to_string()),
        document_id: Some(performance_helpers::FIRST_DOCUMENT_ID.to_string()),
        question: Some("What matters about Benchmark Entity 0999?".to_string()),
        loaded_document: None,
        loaded_context_documents: Vec::new(),
        context_documents: Vec::new(),
        context_limit: Some(32_768),
    })
    .expect("assemble context");
    performance_helpers::assert_elapsed("context assembly", started, Duration::from_secs(2));

    assert_eq!(response.workspace.documents.len(), 100);
    assert_eq!(response.workspace.world_entries.len(), 1_000);
    assert!(response
        .context_candidates
        .iter()
        .any(|candidate| candidate.title == "Benchmark Entity 0999"));
}
