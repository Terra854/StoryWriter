// Locks the Tauri command contract for Structured Responses and protects the payload shape
// consumed by the TypeScript frontend.
use storytelling_ai_canvas_lib::cmd::ai_harness_structured_responses::{
    interpret_structured_response, list_structured_response_contracts,
};
use storytelling_ai_canvas_lib::models::ai_harness_structured_responses::StructuredResponseInterpretRequest;

/// Checks that structured response commands interpret expected envelopes.
#[test]
fn structured_response_commands_interpret_expected_envelopes() {
    let contracts = list_structured_response_contracts();
    let assistant_contract = contracts
        .contracts
        .iter()
        .find(|contract| contract.workflow == "assistant_chat")
        .expect("assistant contract");

    assert!(assistant_contract.required_fields.contains(&"workflow".to_string()));

    let interpreted = interpret_structured_response(StructuredResponseInterpretRequest {
        workflow: "assistant_chat".to_string(),
        raw_response: r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"Answer","proposed_actions":[],"metadata":{},"warnings":[],"errors":[]}"#.to_string(),
    })
    .expect("interpreted");

    assert!(!interpreted.recovered);
    assert_eq!(interpreted.response.workflow, "assistant_chat");
}
