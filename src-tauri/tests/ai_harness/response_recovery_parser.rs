// Validates Response Recovery parser recovery for model responses that arrive in imperfect formats.
use storytelling_ai_canvas_lib::models::ai_harness_structured_responses::StructuredResponseInterpretRequest;
use storytelling_ai_canvas_lib::services::ai_harness::response_recovery::interpret_structured_response;

/// Checks that recovery converts plain text to structured response.
#[test]
fn recovery_converts_plain_text_to_structured_response() {
    let result = interpret_structured_response(StructuredResponseInterpretRequest {
        workflow: "assistant_chat".to_string(),
        raw_response: "Try sharpening the scene objective.".to_string(),
    })
    .expect("plain text recovery");

    assert!(result.recovered);
    assert!(!result.safe_failure);
    assert_eq!(result.response.workflow, "assistant_chat");
    assert_eq!(result.response.user_visible_text, "Try sharpening the scene objective.");
    assert!(result.response.warnings.iter().any(|warning| warning.contains("plain text")));
}

/// Checks that recovery turns wrong workflow into safe failure.
#[test]
fn recovery_turns_wrong_workflow_into_safe_failure() {
    let result = interpret_structured_response(StructuredResponseInterpretRequest {
        workflow: "assistant_chat".to_string(),
        raw_response: r#"{"workflow":"rewrite","status":"success","user_visible_text":"Replace it.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string(),
    })
    .expect("wrong workflow recovery");

    assert!(result.recovered);
    assert!(result.safe_failure);
    assert_eq!(result.response.workflow, "assistant_chat");
    assert_eq!(result.response.status, "error");
    assert!(result.response.errors[0].contains("Expected workflow assistant_chat"));
}
