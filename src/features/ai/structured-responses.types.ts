/**
 * Defines TypeScript contracts for Structured responses. These shapes mirror backend
 * responses, project files, or shared UI state used by the ai code.
 */
export interface StructuredResponseContract {
  id: string;
  workflow: string;
  title: string;
  required_fields: string[];
  proposed_action_types: string[];
  recovery_strategy: string;
}

/**
 * Describes the Structured Response Contract List Result shape used by the Structured
 * responses workflow.
 */
export interface StructuredResponseContractListResult {
  contracts: StructuredResponseContract[];
}

/**
 * Describes the Structured Response Envelope shape used by the Structured responses workflow.
 */
export interface StructuredResponseEnvelope {
  workflow: string;
  status: string;
  user_visible_text: string;
  proposed_actions: unknown[];
  metadata: Record<string, unknown>;
  warnings: string[];
  errors: string[];
}

/**
 * Describes the Structured Response Interpret Result shape used by the Structured responses
 * workflow.
 */
export interface StructuredResponseInterpretResult {
  response: StructuredResponseEnvelope;
  contract: StructuredResponseContract;
  recovered: boolean;
  recovery_notes: string[];
  raw_response_preserved: boolean;
  safe_failure: boolean;
}
