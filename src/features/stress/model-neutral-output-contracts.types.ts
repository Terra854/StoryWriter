/**
 * Defines TypeScript contracts for Model neutral output contracts. These shapes mirror backend
 * responses, project files, or shared UI state used by the stress code.
 */
export interface ModelNeutralOutputContractListRequest {
  workflow?: string | null;
  include_examples?: boolean;
}

/**
 * Describes the Model Neutral Output Example shape used by the Model neutral output contracts
 * workflow.
 */
export interface ModelNeutralOutputExample {
  label: string;
  workflow: string;
  raw_response: string;
  expected_status: string;
  expected_safe_failure: boolean;
}

/**
 * Describes the Model Neutral Output Contract Summary shape used by the Model neutral output
 * contracts workflow.
 */
export interface ModelNeutralOutputContractSummary {
  id: string;
  workflow: string;
  title: string;
  required_fields: string[];
  proposed_action_types: string[];
  recovery_strategy: string;
  response_modes: string[];
  prompt_template_ids: string[];
  examples: ModelNeutralOutputExample[];
}

/**
 * Describes the Model Neutral Output Contract List Result shape used by the Model neutral
 * output contracts workflow.
 */
export interface ModelNeutralOutputContractListResult {
  contracts: ModelNeutralOutputContractSummary[];
}

/**
 * Describes the Model Neutral Output Contract Request shape used by the Model neutral output
 * contracts workflow.
 */
export interface ModelNeutralOutputContractRequest {
  id?: string | null;
  workflow?: string | null;
}

/**
 * Describes the Model Neutral Output Interpretation shape used by the Model neutral output
 * contracts workflow.
 */
export interface ModelNeutralOutputInterpretation {
  label: string;
  workflow: string;
  contract_id: string;
  status: string;
  recovered: boolean;
  safe_failure: boolean;
  proposed_action_count: number;
  metadata_keys: string[];
  recovery_notes: string[];
  user_visible_text: string;
}

/**
 * Describes the Model Neutral Output Contract Detail shape used by the Model neutral output
 * contracts workflow.
 */
export interface ModelNeutralOutputContractDetail {
  contract: ModelNeutralOutputContractSummary;
  interpretations: ModelNeutralOutputInterpretation[];
}

/**
 * Describes the Model Neutral Output Contract Report Request shape used by the Model neutral
 * output contracts workflow.
 */
export interface ModelNeutralOutputContractReportRequest {
  output_dir?: string;
  include_examples?: boolean;
}

/**
 * Describes the Model Neutral Output Contract Validation Issue shape used by the Model neutral
 * output contracts workflow.
 */
export interface ModelNeutralOutputContractValidationIssue {
  severity: string;
  workflow: string;
  message: string;
}

/**
 * Describes the Model Neutral Output Contract Report shape used by the Model neutral output
 * contracts workflow.
 */
export interface ModelNeutralOutputContractReport {
  status: string;
  contract_count: number;
  workflow_count: number;
  contracts: ModelNeutralOutputContractSummary[];
  interpretations: ModelNeutralOutputInterpretation[];
  validation_issues: ModelNeutralOutputContractValidationIssue[];
  report_path?: string | null;
  warnings: string[];
}

/**
 * Describes the Model Neutral Output Contracts View Model shape used by the Model neutral
 * output contracts workflow.
 */
export interface ModelNeutralOutputContractsViewModel {
  title: string;
  statusLabel: string;
  contractLabel: string;
  workflowLabel: string;
  interpretationLabel: string;
  reportLabel: string;
}
