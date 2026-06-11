/**
 * Owns client-side state transitions for Response recovery. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { ResponseRecoveryResult } from './response-recovery.types';

/**
 * Performs the response Recovery Summary operation used by the Response recovery workflow.
 */
export function responseRecoverySummary(result?: ResponseRecoveryResult | null): string {
  if (!result) {
    return 'Recovery enabled for malformed model responses';
  }
  if (result.safe_failure) {
    return 'Malformed response converted to a safe failure';
  }
  if (result.recovered) {
    return 'Malformed response recovered into a structured envelope';
  }
  return 'Response parsed without recovery';
}
