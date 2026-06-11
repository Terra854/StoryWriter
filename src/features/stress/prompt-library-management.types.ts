/**
 * Defines TypeScript contracts for Prompt library management. These shapes mirror backend
 * responses, project files, or shared UI state used by the stress code.
 */
export interface PromptLibraryListRequest {
  workflow?: string | null;
  category?: string | null;
  include_body?: boolean;
}

/**
 * Describes the Prompt Library Template Summary shape used by the Prompt library management
 * workflow.
 */
export interface PromptLibraryTemplateSummary {
  id: string;
  workflow: string;
  version: string;
  title: string;
  purpose: string;
  template_path: string;
  expected_response_contract_id: string;
  category: string;
  model_notes: string[];
  body_preview?: string | null;
}

/**
 * Describes the Prompt Library List Result shape used by the Prompt library management
 * workflow.
 */
export interface PromptLibraryListResult {
  templates: PromptLibraryTemplateSummary[];
}

/**
 * Describes the Prompt Library Template Request shape used by the Prompt library management
 * workflow.
 */
export interface PromptLibraryTemplateRequest {
  id?: string | null;
  workflow?: string | null;
}

/**
 * Describes the Structured Response Contract Summary shape used by the Prompt library
 * management workflow.
 */
export interface StructuredResponseContractSummary {
  id: string;
  workflow: string;
  title: string;
  required_fields: string[];
  proposed_action_types: string[];
  recovery_strategy: string;
}

/**
 * Describes the Prompt Library Template Detail shape used by the Prompt library management
 * workflow.
 */
export interface PromptLibraryTemplateDetail {
  template: PromptLibraryTemplateSummary;
  system_prompt: string;
  response_contract: StructuredResponseContractSummary;
}

/**
 * Describes the Prompt Library Validation Issue shape used by the Prompt library management
 * workflow.
 */
export interface PromptLibraryValidationIssue {
  severity: string;
  template_id: string;
  message: string;
}

/**
 * Describes the Prompt Library Report Request shape used by the Prompt library management
 * workflow.
 */
export interface PromptLibraryReportRequest {
  output_dir?: string;
  include_body?: boolean;
}

/**
 * Describes the Prompt Library Report shape used by the Prompt library management workflow.
 */
export interface PromptLibraryReport {
  status: string;
  template_count: number;
  categories: string[];
  templates: PromptLibraryTemplateSummary[];
  validation_issues: PromptLibraryValidationIssue[];
  report_path?: string | null;
  warnings: string[];
}

/**
 * Describes the Prompt Library View Model shape used by the Prompt library management
 * workflow.
 */
export interface PromptLibraryViewModel {
  title: string;
  statusLabel: string;
  templateLabel: string;
  categoryLabel: string;
  reportLabel: string;
}
