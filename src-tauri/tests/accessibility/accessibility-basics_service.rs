// Exercises Accessibility Basics service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::services::accessibility::basics::accessibility_basics_status;

/// A missing audit cannot imply that the author's current interface passed inspection.
#[test]
fn accessibility_basics_status_never_fabricates_measurements() {
    let response = accessibility_basics_status();
    assert!(response.checks.is_empty());
    assert!(!response.ready);
    assert_eq!(response.pass_count, 0);
    assert_eq!(response.warning_count, 0);
    assert_eq!(response.fail_count, 0);
}
