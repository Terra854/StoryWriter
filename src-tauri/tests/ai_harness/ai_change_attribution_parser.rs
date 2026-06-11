// Validates AI Change Attribution parser recovery for model responses that arrive in imperfect formats.
use storytelling_ai_canvas_lib::models::ai_harness_structured_responses::StructuredResponseInterpretRequest;
use storytelling_ai_canvas_lib::services::ai_harness::response_recovery::interpret_structured_response;

/// Checks that change attribution parser accepts standard metadata response.
#[test]
fn change_attribution_parser_accepts_standard_metadata_response() {
    let response = interpret_structured_response(StructuredResponseInterpretRequest {
        workflow: "ai_change_attribution".to_string(),
        raw_response: r#"{"workflow":"ai_change_attribution","status":"success","user_visible_text":"Revision history includes 1 manual and 1 AI-assisted change.","proposed_actions":[],"metadata":{"manual_count":1,"ai_assisted_count":1},"warnings":[],"errors":[]}"#.to_string(),
    })
    .expect("response");

    assert_eq!(response.response.workflow, "ai_change_attribution");
    assert_eq!(response.response.metadata["manual_count"], 1);
}
