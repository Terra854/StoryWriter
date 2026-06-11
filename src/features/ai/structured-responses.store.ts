/**
 * Owns client-side state transitions for Structured responses. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { StructuredResponseContract } from './structured-responses.types';

/**
 * Stores the STRUCTURED RESPONSE REQUIRED FIELDS value used by the Structured responses
 * workflow.
 */
export const STRUCTURED_RESPONSE_REQUIRED_FIELDS = [
  'workflow',
  'status',
  'user_visible_text',
  'proposed_actions',
  'metadata',
  'warnings',
  'errors',
];

/**
 * Stores the BUILT IN STRUCTURED RESPONSE CONTRACTS value used by the Structured responses
 * workflow.
 */
export const BUILT_IN_STRUCTURED_RESPONSE_CONTRACTS: StructuredResponseContract[] = [
  'assistant_chat',
  'continue',
  'rewrite',
  'expand',
  'condense',
  'custom_prompt',
  'continuity_audit',
  'quality_evaluation',
  'stress_test',
].map((workflow) => ({
  id: `${workflow.replace(/_/g, '-')}-response-v1`,
  workflow,
  title: `${workflow.replace(/_/g, ' ')} response`,
  required_fields: STRUCTURED_RESPONSE_REQUIRED_FIELDS,
  proposed_action_types: [],
  recovery_strategy: 'Recover common wrappers and incomplete envelopes before failing safely.',
}));

/**
 * Performs the structured Response Summary operation used by the Structured responses
 * workflow.
 */
export function structuredResponseSummary(
  contracts: StructuredResponseContract[] = BUILT_IN_STRUCTURED_RESPONSE_CONTRACTS,
): string {
  return `${contracts.length} structured response contracts`;
}
