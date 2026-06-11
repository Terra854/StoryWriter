/**
 * Wraps Tauri command calls for Tool action parsing. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  ToolActionParseRequest,
  ToolActionParseResult,
  ToolActionParsingReport,
  ToolActionParsingReportRequest,
} from './tool-action-parsing.types';

/**
 * Performs the parse Tool Actions operation used by the Tool action parsing workflow.
 */
export function parseToolActions(request: ToolActionParseRequest): Promise<ToolActionParseResult> {
  return invokeCommand<ToolActionParseResult>('parse_tool_actions', { request });
}

/**
 * Performs the export Tool Action Parsing Report operation used by the Tool action parsing
 * workflow.
 */
export function exportToolActionParsingReport(
  request: ToolActionParsingReportRequest,
): Promise<ToolActionParsingReport> {
  return invokeCommand<ToolActionParsingReport>('export_tool_action_parsing_report', { request });
}
