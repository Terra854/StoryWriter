// Exercises Tool Action Parsing service behavior below the Tauri command layer.
use std::path::Path;

use storytelling_ai_canvas_lib::models::stress_runner_tool_action_parsing::{
    ToolActionParseRequest, ToolActionParsingReportRequest,
};
use storytelling_ai_canvas_lib::services::stress_runner::tool_action_parsing::{
    export_tool_action_parsing_report, parse_tool_actions,
};

/// Checks that service separates visible text from reviewable actions.
#[test]
fn service_separates_visible_text_from_reviewable_actions() {
    let parsed = parse_tool_actions(ToolActionParseRequest {
        workflow: "continuity_audit".to_string(),
        raw_response: r#"{"workflow":"continuity_audit","status":"success","user_visible_text":"One issue found.","proposed_actions":[{"create_continuity_issue":{"severity":"High","message":"The scene contradicts a loaded profile."}}],"metadata":{},"warnings":[],"errors":[]}"#.to_string(),
        include_raw_actions: true,
    })
    .expect("parsed continuity action");

    assert_eq!(parsed.user_visible_text, "One issue found.");
    assert_eq!(parsed.valid_action_count, 1);
    assert_eq!(parsed.actions[0].action_type, "create_continuity_issue");
    assert!(parsed.actions[0].review_required);
    assert!(parsed.actions[0].raw_action.is_some());
}

/// Checks that service recovers tool calls when actions are not in proposed actions.
#[test]
fn service_recovers_tool_calls_when_actions_are_not_in_proposed_actions() {
    let parsed = parse_tool_actions(ToolActionParseRequest {
        workflow: "assistant_chat".to_string(),
        raw_response: r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I need context first.","tool_calls":[{"function":{"name":"request_context_documents","arguments":"{\"document_ids\":[\"world-entry:yuzuki\"],\"reason\":\"Mentioned by the user.\"}"}}],"metadata":{},"warnings":[],"errors":[]}"#.to_string(),
        include_raw_actions: false,
    })
    .expect("parsed tool call");

    assert_eq!(parsed.action_count, 1);
    assert_eq!(parsed.valid_action_count, 1);
    assert_eq!(parsed.actions[0].action_type, "request_context_documents");
    assert!(!parsed.actions[0].review_required);
}

/// Checks that service marks unsupported actions without applying them.
#[test]
fn service_marks_unsupported_actions_without_applying_them() {
    let parsed = parse_tool_actions(ToolActionParseRequest {
        workflow: "assistant_chat".to_string(),
        raw_response: r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I cannot delete the project.","proposed_actions":[{"action_type":"delete_project","project_id":"project-1"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string(),
        include_raw_actions: false,
    })
    .expect("parsed unsupported action");

    assert_eq!(parsed.status, "needs_review");
    assert_eq!(parsed.unsupported_action_count, 1);
    assert_eq!(parsed.actions[0].status, "unsupported");
    assert!(parsed.actions[0].errors.iter().any(|error| error.contains("not allowed")));
}

/// Checks that service exports tool action report for external harnesses.
#[test]
fn service_exports_tool_action_report_for_external_harnesses() {
    let output = tempfile::tempdir().expect("output dir");
    let report = export_tool_action_parsing_report(ToolActionParsingReportRequest {
        output_dir: output.path().to_string_lossy().to_string(),
        include_samples: true,
    })
    .expect("report");

    assert_eq!(report.status, "ready");
    assert!(report.parsed_samples.iter().any(|sample| sample.unsupported_action_count == 1));
    assert!(report.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}
