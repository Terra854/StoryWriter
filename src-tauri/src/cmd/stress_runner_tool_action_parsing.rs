// Exposes Stress runner tool action parsing operations as Tauri commands. Command functions
// deserialize renderer payloads, delegate to services, and return frontend-safe errors.
use crate::models::stress_runner_tool_action_parsing::{
    ToolActionParseRequest, ToolActionParseResult, ToolActionParsingReport,
    ToolActionParsingReportRequest,
};
use crate::services::stress_runner::tool_action_parsing;

/// Handles the parse tool actions Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn parse_tool_actions(
    request: ToolActionParseRequest,
) -> Result<ToolActionParseResult, String> {
    tool_action_parsing::parse_tool_actions(request)
}

/// Handles the export tool action parsing report Tauri command by validating inputs and
/// delegating to backend services.
#[tauri::command]
pub fn export_tool_action_parsing_report(
    request: ToolActionParsingReportRequest,
) -> Result<ToolActionParsingReport, String> {
    tool_action_parsing::export_tool_action_parsing_report(request)
}
