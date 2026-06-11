/**
 * Wraps Tauri command calls for Structured responses. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  StructuredResponseContractListResult,
  StructuredResponseInterpretResult,
} from './structured-responses.types';

/**
 * Performs the list Structured Response Contracts operation used by the Structured responses
 * workflow.
 */
export function listStructuredResponseContracts(): Promise<StructuredResponseContractListResult> {
  return invokeCommand<StructuredResponseContractListResult>('list_structured_response_contracts');
}

/**
 * Performs the interpret Structured Response operation used by the Structured responses
 * workflow.
 */
export function interpretStructuredResponse(
  workflow: string,
  rawResponse: string,
): Promise<StructuredResponseInterpretResult> {
  return invokeCommand<StructuredResponseInterpretResult>('interpret_structured_response', {
    request: {
      workflow,
      raw_response: rawResponse,
    },
  });
}
