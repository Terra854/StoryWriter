// Validates Assistant Chat parser recovery for model responses that arrive in imperfect formats.
use storytelling_ai_canvas_lib::services::ai_harness::assistant_chat::parse_assistant_chat_response;

/// Checks that assistant chat parser recovers json from markdown fence.
#[test]
fn assistant_chat_parser_recovers_json_from_markdown_fence() {
    let parsed = parse_assistant_chat_response(
        r#"```json
{"workflow":"assistant_chat","status":"success","user_visible_text":"Answer.","proposed_actions":[],"metadata":{"summary":"ok"},"warnings":[],"errors":[]}
```"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "assistant_chat");
    assert_eq!(parsed.user_visible_text, "Answer.");
}

/// Checks that assistant chat parser recovers missing workflow field.
#[test]
fn assistant_chat_parser_recovers_missing_workflow_field() {
    let parsed = parse_assistant_chat_response(
        r#"{"status":"success","content":"Answer from an incomplete envelope."}"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "assistant_chat");
    assert_eq!(parsed.user_visible_text, "Answer from an incomplete envelope.");
    assert!(parsed.warnings.iter().any(|warning| warning.contains("workflow")));
}

/// Checks that assistant chat parser recovers answer shaped json without envelope text.
#[test]
fn assistant_chat_parser_recovers_answer_shaped_json_without_envelope_text() {
    let parsed = parse_assistant_chat_response(
        r#"{"bridge_reference":"Mara cut the west rope.","seventh_bell_reference":"The under-streets will flood."}"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "assistant_chat");
    assert!(parsed.user_visible_text.contains("bridge_reference"));
    assert!(parsed.warnings.iter().any(|warning| warning.contains("answer-shaped JSON")));
}
