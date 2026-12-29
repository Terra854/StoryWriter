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

/// Reproduce the audit's one-versus-four comparison without looking at the author's Home list.
/// Deliberately report each stage independently rather than imposing a machine-specific limit.
#[test]
#[ignore = "local phase timing with four 100-chapter, 1,000-entry projects"]
fn measure_open_stages_with_recents() {
    use std::path::Path;
    use storytelling_ai_canvas_lib::services::project_store::recent_projects::{
        list_recent_projects, remember_for_open,
    };
    let home = tempfile::tempdir().unwrap();
    let mut fixtures = Vec::new();
    for n in 1..=4 {
        fixtures.push(performance_helpers::create_benchmark_project(
            &format!("Open stages {n}"),
            100,
            1000,
            "open needle",
        ));
        let root = Path::new(&fixtures.last().unwrap().project_path);
        remember_for_open(home.path(), root).unwrap();
        if n != 1 && n != 4 {
            continue;
        }
        for trial in 1..=3 {
            let start = Instant::now();
            let list = list_recent_projects(home.path()).unwrap();
            let home_us = start.elapsed().as_micros();
            assert_eq!(list.len(), n);
            assert!(list[0].word_count > 0);
            let start = Instant::now();
            remember_for_open(home.path(), root).unwrap();
            let remember_us = start.elapsed().as_micros();
            let start = Instant::now();
            let workspace = project_lifecycle::read_workspace(root).unwrap();
            let summary_us = start.elapsed().as_micros();
            let start = Instant::now();
            let active = project_lifecycle::read_active_document(root).unwrap().unwrap();
            let active_us = start.elapsed().as_micros();
            assert_eq!(workspace.documents.len(), 100);
            assert_eq!(workspace.world_entries.len(), 1000);
            assert_eq!(active.document_id, performance_helpers::FIRST_DOCUMENT_ID);
            eprintln!("OPEN projects={n} trial={trial} home_us={home_us} remember_us={remember_us} summary_us={summary_us} active_us={active_us}");
        }
    }
}
