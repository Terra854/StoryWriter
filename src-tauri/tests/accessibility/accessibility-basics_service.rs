// Exercises Accessibility Basics service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::services::accessibility::basics::accessibility_basics_status;

/// Checks that accessibility basics status covers core workflows.
#[test]
fn accessibility_basics_status_covers_core_workflows() {
    let response = accessibility_basics_status();
    let workflows: Vec<_> = response.checks.iter().map(|check| check.workflow.as_str()).collect();

    assert_eq!(workflows, vec!["create", "open", "edit", "save", "search", "settings"]);
    assert!(response.ready);
    assert_eq!(response.fail_count, 0);
}
