/**
 * Wraps Tauri command calls for Instruction packs. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { InstructionPackDetail, InstructionPackListResult } from './instruction-packs.types';

/**
 * Performs the list Instruction Packs operation used by the Instruction packs workflow.
 */
export function listInstructionPacks(): Promise<InstructionPackListResult> {
  return invokeCommand<InstructionPackListResult>('list_instruction_packs');
}

/**
 * Performs the get Instruction Pack operation used by the Instruction packs workflow.
 */
export function getInstructionPack(workflow: string): Promise<InstructionPackDetail> {
  return invokeCommand<InstructionPackDetail>('get_instruction_pack', {
    request: { workflow },
  });
}
