/**
 * Wraps Tauri command calls for Accessibility basics. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type { AccessibilityBasicsReport } from './accessibility-basics.types';

/**
 * Describes the Accessibility Basics Response shape used by the Accessibility basics workflow.
 */
interface AccessibilityBasicsResponse {
  checks: AccessibilityBasicsReport['checks'];
  pass_count: number;
  warning_count: number;
  fail_count: number;
  ready: boolean;
}

/** Calls the backend command that performs the load accessibility basics status workflow. */
export async function loadAccessibilityBasicsStatus(): Promise<AccessibilityBasicsReport> {
  const response = await invokeCommand<AccessibilityBasicsResponse>('accessibility_basics_status');
  return {
    checks: response.checks,
    passCount: response.pass_count,
    warningCount: response.warning_count,
    failCount: response.fail_count,
    ready: response.ready,
  };
}
