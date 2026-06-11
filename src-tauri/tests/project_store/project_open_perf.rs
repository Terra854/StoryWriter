// Guards Project Open performance budgets with deterministic fixture projects.
use std::time::{Duration, Instant};

use storytelling_ai_canvas_lib::services::project_store::project_lifecycle;

/// Includes performance guard tests for Performance Helpers.
#[path = "../support/performance_helpers.rs"]
mod performance_helpers;

/// Checks that opens large project workspace under phase83 baseline.
#[test]
fn opens_large_project_workspace_under_phase83_baseline() {
    let fixture =
        performance_helpers::create_benchmark_project("Open Performance", 40, 250, "open needle");

    let started = Instant::now();
    let project = project_lifecycle::open_project(&fixture.project_path).expect("open project");
    let workspace = project_lifecycle::read_workspace(&project.path).expect("workspace");
    let elapsed = performance_helpers::assert_elapsed(
        "project open plus workspace read",
        started,
        Duration::from_secs(2),
    );

    assert_eq!(workspace.documents.len(), 40);
    assert_eq!(workspace.world_entries.len(), 250);
    assert!(elapsed.as_millis() > 0 || !workspace.open_tabs.is_empty());
}
