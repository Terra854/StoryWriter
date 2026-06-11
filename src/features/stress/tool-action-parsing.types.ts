/**
 * Defines TypeScript contracts for Tool action parsing. These shapes mirror backend responses,
 * project files, or shared UI state used by the stress code.
 */
export interface ToolActionParseRequest {
  workflow: string;
  raw_response: string;
  include_raw_actions: boolean;
}

/**
 * Describes the Parsed Tool Action shape used by the Tool action parsing workflow.
 */
export interface ParsedToolAction {
  index: number;
  action_type: string;
  source_action_type: string;
  status: string;
  review_required: boolean;
  payload: unknown;
  raw_action?: unknown | null;
  warnings: string[];
  errors: string[];
}

/**
 * Describes the Tool Action Parse Result shape used by the Tool action parsing workflow.
 */
export interface ToolActionParseResult {
  workflow: string;
  contract_id: string;
  status: string;
  user_visible_text: string;
  recovered: boolean;
  safe_failure: boolean;
  action_count: number;
  valid_action_count: number;
  invalid_action_count: number;
  unsupported_action_count: number;
  actions: ParsedToolAction[];
  warnings: string[];
  recovery_notes: string[];
  errors: string[];
}

/**
 * Describes the Tool Action Parsing Report Request shape used by the Tool action parsing
 * workflow.
 */
export interface ToolActionParsingReportRequest {
  output_dir?: string;
  include_samples?: boolean;
}

/**
 * Describes the Tool Action Parsing Validation Issue shape used by the Tool action parsing
 * workflow.
 */
export interface ToolActionParsingValidationIssue {
  severity: string;
  workflow: string;
  message: string;
}

/**
 * Describes the Tool Action Parsing Report shape used by the Tool action parsing workflow.
 */
export interface ToolActionParsingReport {
  status: string;
  sample_count: number;
  parsed_samples: ToolActionParseResult[];
  validation_issues: ToolActionParsingValidationIssue[];
  report_path?: string | null;
  warnings: string[];
}

/**
 * Describes the Tool Action Parsing View Model shape used by the Tool action parsing workflow.
 */
export interface ToolActionParsingViewModel {
  title: string;
  statusLabel: string;
  actionLabel: string;
  validLabel: string;
  reviewLabel: string;
  reportLabel: string;
}
