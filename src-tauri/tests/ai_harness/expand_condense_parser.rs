// Validates Expand Condense parser recovery for model responses that arrive in imperfect formats.
use storytelling_ai_canvas_lib::services::ai_harness::selection_edit::parse_selection_edit_response;

/// Checks that expand condense parser recovers expand and condense payloads.
#[test]
fn expand_condense_parser_recovers_expand_and_condense_payloads() {
    let expanded = parse_selection_edit_response(
        "expand",
        r#"{"workflow":"expand","status":"success","user_visible_text":"Expanded.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"Expanded."}],"metadata":{},"warnings":[],"errors":[]}"#,
    )
    .expect("expand parsed");
    let condensed = parse_selection_edit_response(
        "condense",
        r#"{"workflow":"condense","status":"success","user_visible_text":"Condensed.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"Condensed."}],"metadata":{},"warnings":[],"errors":[]}"#,
    )
    .expect("condense parsed");

    assert_eq!(expanded.workflow, "expand");
    assert_eq!(condensed.workflow, "condense");
}
