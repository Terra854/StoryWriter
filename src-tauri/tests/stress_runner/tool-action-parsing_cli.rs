// Exercises the Tool Action Parsing CLI entrypoint and its durable report output.
use std::path::Path;

use storytelling_ai_canvas_lib::harness_cli::tool_action_parsing::export_tool_action_parsing_report_cli;
use storytelling_ai_canvas_lib::models::stress_runner_tool_action_parsing::ToolActionParsingReportRequest;

/// Checks that cli entrypoint writes tool action parsing report.
#[test]
fn cli_entrypoint_writes_tool_action_parsing_report() {
    let output = tempfile::tempdir().expect("output dir");
    let report = export_tool_action_parsing_report_cli(ToolActionParsingReportRequest {
        output_dir: output.path().to_string_lossy().to_string(),
        include_samples: false,
    })
    .expect("cli report");

    assert_eq!(report.status, "ready");
    assert!(report.report_path.as_ref().is_some_and(|path| Path::new(path).exists()));
}
