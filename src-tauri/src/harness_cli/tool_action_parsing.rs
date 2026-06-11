// Defines Rust backend wiring for Tool action parsing.
use crate::models::stress_runner_tool_action_parsing::{
    ToolActionParsingReport, ToolActionParsingReportRequest,
};
use crate::services::stress_runner::tool_action_parsing;

/// Implements the export tool action parsing report cli operation for Tool action parsing.
pub fn export_tool_action_parsing_report_cli(
    request: ToolActionParsingReportRequest,
) -> Result<ToolActionParsingReport, String> {
    tool_action_parsing::export_tool_action_parsing_report(request)
}
