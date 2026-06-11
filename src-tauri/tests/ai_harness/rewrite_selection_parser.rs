// Validates Rewrite Selection parser recovery for model responses that arrive in imperfect formats.
use storytelling_ai_canvas_lib::services::ai_harness::selection_edit::parse_selection_edit_response;

/// Checks that rewrite selection parser recovers json from markdown fence.
#[test]
fn rewrite_selection_parser_recovers_json_from_markdown_fence() {
    let parsed = parse_selection_edit_response(
        "rewrite",
        r#"```json
{"workflow":"rewrite","status":"success","user_visible_text":"The revised line.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"The revised line."}],"metadata":{"summary":"ok"},"warnings":[],"errors":[]}
```"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "rewrite");
    assert_eq!(parsed.user_visible_text, "The revised line.");
    assert!(parsed
        .proposed_actions
        .iter()
        .any(|action| action.get("action_type").and_then(|value| value.as_str())
            == Some("stage_manuscript_text")));
}

/// Checks that expand selection parser recovers missing workflow field.
#[test]
fn expand_selection_parser_recovers_missing_workflow_field() {
    let parsed = parse_selection_edit_response(
        "expand",
        r#"{"status":"success","content":"Expanded line."}"#,
    )
    .expect("parsed");

    assert_eq!(parsed.workflow, "expand");
    assert_eq!(parsed.user_visible_text, "Expanded line.");
    assert!(parsed.warnings.iter().any(|warning| warning.contains("workflow")));
}
