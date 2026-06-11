// Locks the Tauri command contract for Accessibility Basics and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::accessibility::accessibility_basics_status;

/// Checks that accessibility basics command returns contract shape.
#[test]
fn accessibility_basics_command_returns_contract_shape() {
    let response = accessibility_basics_status();

    assert!(response.ready);
    assert_eq!(response.pass_count, response.checks.len());
    assert!(response.checks.iter().any(|check| check.id == "editor-label"));
}
