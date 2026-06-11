// Validates Structured Responses parser recovery for model responses that arrive in imperfect formats.
use storytelling_ai_canvas_lib::models::ai_harness_structured_responses::StructuredResponseInterpretRequest;
use storytelling_ai_canvas_lib::services::ai_harness::response_recovery::interpret_structured_response;

/// Checks that structured response parser keeps valid envelope unrecovered.
#[test]
fn structured_response_parser_keeps_valid_envelope_unrecovered() {
    let result = interpret_structured_response(StructuredResponseInterpretRequest {
        workflow: "rewrite".to_string(),
        raw_response: r#"{"workflow":"rewrite","status":"success","user_visible_text":"Replacement.","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string(),
    })
    .expect("interpreted");

    assert!(!result.recovered);
    assert_eq!(result.response.user_visible_text, "Replacement.");
}

/// Checks that structured response parser escapes raw line breaks inside json strings.
#[test]
fn structured_response_parser_escapes_raw_line_breaks_inside_json_strings() {
    let result = interpret_structured_response(StructuredResponseInterpretRequest {
        workflow: "assistant_chat".to_string(),
        raw_response: "```json\n{\"workflow\":\"assistant_chat\",\"status\":\"success\",\"user_visible_text\":\"Done.\",\"proposed_actions\":[{\"action_type\":\"stage_manuscript_text\",\"original_text\":\"Line one\nLine two\",\"replacement_text\":\"Line one revised\nLine two\",\"review_mode\":\"replace\"}],\"metadata\":{},\"warnings\":[],\"errors\":[]}\n```".to_string(),
    })
    .expect("interpreted");

    assert!(!result.recovered);
    assert_eq!(result.response.proposed_actions[0]["original_text"], "Line one\nLine two");
}
