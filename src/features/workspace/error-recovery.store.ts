/**
 * Owns client-side state transitions for Error recovery. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { ErrorRecoveryInput, RecoverableError } from './error-recovery.types';

/**
 * Performs the recoverable Error From Unknown operation used by the Error recovery workflow.
 */
export function recoverableErrorFromUnknown({
  error,
  fallbackMessage,
  fallbackRecovery = [],
}: ErrorRecoveryInput): RecoverableError {
  if (isRecoverableError(error)) {
    return {
      code: error.code,
      message: error.message || fallbackMessage,
      recovery: Array.isArray(error.recovery) ? error.recovery : fallbackRecovery,
    };
  }

  if (typeof error === 'string') {
    const parsed = parseRecoverableErrorJson(error);
    if (parsed) return parsed;
    return { code: 'unknown', message: error || fallbackMessage, recovery: fallbackRecovery };
  }

  if (error instanceof Error) {
    return {
      code: error.name || 'error',
      message: error.message || fallbackMessage,
      recovery: fallbackRecovery,
    };
  }

  return { code: 'unknown', message: fallbackMessage, recovery: fallbackRecovery };
}

/**
 * Performs the recoverable Error Text operation used by the Error recovery workflow.
 */
export function recoverableErrorText(error: RecoverableError): string {
  if (error.recovery.length === 0) return error.message;
  return `${error.message} ${error.recovery.join(' ')}`;
}

/**
 * Performs the format Recoverable Error operation used by the Error recovery workflow.
 */
export function formatRecoverableError(input: ErrorRecoveryInput): string {
  return recoverableErrorText(recoverableErrorFromUnknown(input));
}

/**
 * Performs the parse Recoverable Error Json operation used by the Error recovery workflow.
 */
function parseRecoverableErrorJson(value: string): RecoverableError | null {
  try {
    const parsed = JSON.parse(value);
    if (!isRecoverableError(parsed)) return null;
    return {
      code: parsed.code,
      message: parsed.message,
      recovery: Array.isArray(parsed.recovery) ? parsed.recovery : [],
    };
  } catch {
    return null;
  }
}

/**
 * Performs the is Recoverable Error operation used by the Error recovery workflow.
 */
function isRecoverableError(value: unknown): value is RecoverableError {
  return Boolean(
    value &&
    typeof value === 'object' &&
    'code' in value &&
    'message' in value &&
    typeof (value as { code: unknown }).code === 'string' &&
    typeof (value as { message: unknown }).message === 'string',
  );
}
