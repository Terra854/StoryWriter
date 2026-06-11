// Guards Document Save performance budgets with deterministic fixture projects.
use std::time::{Duration, Instant};

use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Includes performance guard tests for Performance Helpers.
#[path = "../support/performance_helpers.rs"]
mod performance_helpers;

/// Checks that saves typical chapter under plan threshold.
#[test]
fn saves_typical_chapter_under_plan_threshold() {
    let fixture =
        performance_helpers::create_benchmark_project("Save Performance", 1, 10, "save needle");
    let content = format!("# Chapter 1\n\n{}", performance_helpers::paragraph_block(180));

    let started = Instant::now();
    let saved = project_lifecycle::save_document(
        &fixture.project_path,
        performance_helpers::STORY_ID,
        performance_helpers::FIRST_DOCUMENT_ID,
        &content,
    )
    .expect("save document");
    performance_helpers::assert_elapsed("document save", started, Duration::from_millis(500));

    assert!(saved.word_count > 2_000);
    assert_eq!(saved.title, "Chapter 1");
}
