// Validates Context Selection Transparency parser recovery for model responses that arrive in imperfect formats.
use storytelling_ai_canvas_lib::models::ai_harness_context_selection_transparency::ContextSelectionTransparencyRequest;

/// Checks that context selection request deserializes trace lists.
#[test]
fn context_selection_request_deserializes_trace_lists() {
    let request: ContextSelectionTransparencyRequest = serde_json::from_str(
        r#"{
            "context_plan": {
                "id": "context_plan_chapter-1_assistant_chat",
                "workflow": "assistant_chat",
                "included": [{"item_type":"world_entry","id":"entry_lyra","title":"Lyra","content":"","reason":"Pinned by user","priority":0}],
                "truncated": [],
                "excluded": [{"item_type":"world_entry","id":"entry_citadel","title":"Citadel","content":"","reason":"excluded by context budget","priority":10}],
                "estimated_input_tokens": 80,
                "limit": 32768
            }
        }"#,
    )
    .expect("request");

    assert_eq!(request.context_plan.included[0].title, "Lyra");
    assert_eq!(request.context_plan.excluded[0].title, "Citadel");
}
