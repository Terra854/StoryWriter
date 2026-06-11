// Locks the Tauri command contract for Tool Action Parsing and protects the payload shape
// consumed by the TypeScript frontend.
use std::path::Path;

use storytelling_ai_canvas_lib::cmd::stress_runner_tool_action_parsing::{
    export_tool_action_parsing_report, parse_tool_actions,
};
use storytelling_ai_canvas_lib::models::stress_runner_tool_action_parsing::{
    ToolActionParseRequest, ToolActionParsingReportRequest,
};

/// Checks that tool action parsing commands parse and export reviewable actions.
#[test]
fn tool_action_parsing_commands_parse_and_export_reviewable_actions() {
    let parsed = parse_tool_actions(ToolActionParseRequest {
        workflow: "assistant_chat".to_string(),
        raw_response: r#"{"workflow":"assistant_chat","status":"success","user_visible_text":"I staged a revision.","proposed_actions":[{"type":"stageDocumentText","original_text":"old","replacement_text":"new"}],"metadata":{},"warnings":[],"errors":[]}"#.to_string(),
        include_raw_actions: false,
    })
    .expect("parsed actions");

    assert_eq!(parsed.status, "ready");
    assert_eq!(parsed.contract_id, "assistant-chat-response-v1");
    assert_eq!(parsed.action_count, 1);
    assert_eq!(parsed.actions[0].action_type, "stage_manuscript_text");
    assert!(parsed.actions[0].review_required);
    assert!(parsed.actions[0]
        .warnings
        .iter()
        .any(|warning| warning.contains("Normalized action type")));

    let output = tempfile::tempdir().expect("output dir");
    let report = export_tool_action_parsing_report(ToolActionParsingReportRequest {
        output_dir: output.path().to_string_lossy().to_string(),
        include_samples: true,
    })
    .expect("report");

    assert_eq!(report.status, "ready");
    assert!(report.sample_count >= 4);
    assert!(report.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}
