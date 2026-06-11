/**
 * Defines TypeScript contracts for Instruction packs. These shapes mirror backend responses,
 * project files, or shared UI state used by the ai code.
 */
import type { StructuredResponseContract } from './structured-responses.types';

/**
 * Describes the Instruction Template shape used by the Instruction packs workflow.
 */
export interface InstructionTemplate {
  id: string;
  workflow: string;
  version: string;
  title: string;
  purpose: string;
  template_path: string;
  expected_response_contract_id: string;
  model_notes: string[];
}

/**
 * Describes the Instruction Pack Detail shape used by the Instruction packs workflow.
 */
export interface InstructionPackDetail {
  template: InstructionTemplate;
  system_prompt: string;
  response_contract: StructuredResponseContract;
}

/**
 * Describes the Instruction Pack List Result shape used by the Instruction packs workflow.
 */
export interface InstructionPackListResult {
  templates: InstructionTemplate[];
}
