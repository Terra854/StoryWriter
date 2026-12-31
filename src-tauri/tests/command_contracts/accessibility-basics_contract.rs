// Locks the Tauri command contract for Accessibility Basics and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::accessibility::accessibility_basics_status;

/// Checks that accessibility basics command returns contract shape.
#[test]
fn accessibility_basics_command_returns_contract_shape() {
    let response = accessibility_basics_status();

    assert_eq!(
        serde_json::to_value(response).unwrap(),
        serde_json::json!({
            "checks": [], "ready": false, "pass_count": 0, "warning_count": 0, "fail_count": 0
        })
    );
}
