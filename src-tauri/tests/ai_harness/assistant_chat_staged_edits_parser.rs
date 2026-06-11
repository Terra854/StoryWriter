// Validates Assistant Chat Staged Edits parser recovery for model responses that arrive in imperfect formats.
use storytelling_ai_canvas_lib::services::ai_harness::assistant_chat::parse_assistant_chat_response;

/// Checks that assistant chat parser preserves staged edit actions from markdown json.
#[test]
fn assistant_chat_parser_preserves_staged_edit_actions_from_markdown_json() {
    let parsed = parse_assistant_chat_response(
        r#"```json
{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged an edit.","proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"old line","replacement_text":"new line","review_mode":"replace"}],"metadata":{"summary":"staged"},"warnings":[],"errors":[]}
```"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "assistant_chat");
    assert_eq!(parsed.proposed_actions.len(), 1);
    assert_eq!(
        parsed.proposed_actions[0].get("action_type").and_then(|value| value.as_str()),
        Some("stage_manuscript_text")
    );
}

/// Checks that assistant chat parser recovers action only staged edit envelope.
#[test]
fn assistant_chat_parser_recovers_action_only_staged_edit_envelope() {
    let parsed = parse_assistant_chat_response(
        r#"{"proposed_actions":[{"action_type":"stage_manuscript_text","original_text":"old line","replacement_text":"new line"}]}"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "assistant_chat");
    assert_eq!(parsed.proposed_actions.len(), 1);
    assert!(parsed.warnings.iter().any(|warning| warning.contains("user_visible_text")));
}
