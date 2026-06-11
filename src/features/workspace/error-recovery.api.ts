/**
 * Wraps Tauri command calls for Error recovery. Keeping backend invocations here makes payload
 * changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { RecoverableError } from './error-recovery.types';

/**
 * Describes the Recoverable Error Response shape used by the Error recovery workflow.
 */
interface RecoverableErrorResponse {
  code: string;
  message: string;
  recovery: string[];
  severity: string;
}

/**
 * Performs the recoverable Error Guidance operation used by the Error recovery workflow.
 */
export function recoverableErrorGuidance(
  code: string,
  message: string,
  surface?: string,
): Promise<RecoverableError> {
  return invokeCommand<RecoverableErrorResponse>('recoverable_error_guidance', {
    request: {
      code,
      message,
      surface,
    },
  });
}
