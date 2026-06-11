// Exercises Response Recovery service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::ai_harness_structured_responses::StructuredResponseInterpretRequest;
use storytelling_ai_canvas_lib::services::ai_harness::response_recovery::recover_malformed_response;

/// Checks that response recovery service returns safe failure for empty response.
#[test]
fn response_recovery_service_returns_safe_failure_for_empty_response() {
    let result = recover_malformed_response(StructuredResponseInterpretRequest {
        workflow: "assistant_chat".to_string(),
        raw_response: "   ".to_string(),
    })
    .expect("safe failure");

    assert!(result.recovered);
    assert!(result.safe_failure);
    assert_eq!(result.response.status, "error");
    assert!(result.raw_response_preserved);
}
