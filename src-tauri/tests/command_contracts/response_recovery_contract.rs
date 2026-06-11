// Locks the Tauri command contract for Response Recovery and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::ai_harness_response_recovery::recover_malformed_response;
use storytelling_ai_canvas_lib::models::ai_harness_structured_responses::StructuredResponseInterpretRequest;

/// Checks that response recovery command repairs missing envelope fields.
#[test]
fn response_recovery_command_repairs_missing_envelope_fields() {
    let result = recover_malformed_response(StructuredResponseInterpretRequest {
        workflow: "assistant_chat".to_string(),
        raw_response: r#"{"status":"success","content":"Use Lyra as the anchor."}"#.to_string(),
    })
    .expect("recovered");

    assert!(result.recovered);
    assert!(!result.safe_failure);
    assert!(result.raw_response_preserved);
    assert_eq!(result.response.workflow, "assistant_chat");
    assert_eq!(result.response.user_visible_text, "Use Lyra as the anchor.");
}
