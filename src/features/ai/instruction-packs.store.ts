/**
 * Owns client-side state transitions for Instruction packs. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { InstructionTemplate } from './instruction-packs.types';

/**
 * Stores the BUILT IN WORKFLOW LABELS value used by the Instruction packs workflow.
 */
export const BUILT_IN_WORKFLOW_LABELS: Record<string, string> = {
  assistant_chat: 'Assistant chat',
  continue: 'Continue writing',
  rewrite: 'Rewrite selection',
  expand: 'Expand selection',
  condense: 'Condense selection',
  custom_prompt: 'Custom prompt',
  continuity_audit: 'Continuity audit',
  quality_evaluation: 'Quality evaluation',
  stress_test: 'Stress test',
};

/**
 * Stores the BUILT IN INSTRUCTION PACKS value used by the Instruction packs workflow.
 */
export const BUILT_IN_INSTRUCTION_PACKS: InstructionTemplate[] = Object.entries(
  BUILT_IN_WORKFLOW_LABELS,
).map(([workflow, title]) => ({
  id: `${workflow.replace(/_/g, '-')}-v1`,
  workflow,
  version: '1.0.0',
  title,
  purpose: `${title} workflow instructions`,
  template_path: `prompts/${workflow}.md`,
  expected_response_contract_id: `${workflow.replace(/_/g, '-')}-response-v1`,
  model_notes: [],
}));

/**
 * Performs the instruction Pack Summary operation used by the Instruction packs workflow.
 */
export function instructionPackSummary(
  templates: InstructionTemplate[] = BUILT_IN_INSTRUCTION_PACKS,
): string {
  return `${templates.length} workflow-specific instruction packs`;
}
