/**
 * Wraps Tauri command calls for Response recovery. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ResponseRecoveryResult } from './response-recovery.types';

/**
 * Performs the recover Malformed Response operation used by the Response recovery workflow.
 */
export function recoverMalformedResponse(
  workflow: string,
  rawResponse: string,
): Promise<ResponseRecoveryResult> {
  return invokeCommand<ResponseRecoveryResult>('recover_malformed_response', {
    request: {
      workflow,
      raw_response: rawResponse,
    },
  });
}
