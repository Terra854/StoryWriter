/**
 * Wraps Tauri command calls for Harness observability. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  HarnessObservabilityReport,
  HarnessObservabilityReportRequest,
} from './harness-observability.types';

/**
 * Performs the build Harness Observability Report operation used by the Harness observability
 * workflow.
 */
export function buildHarnessObservabilityReport(
  request: HarnessObservabilityReportRequest,
): Promise<HarnessObservabilityReport> {
  return invokeCommand<HarnessObservabilityReport>('build_harness_observability_report', {
    request,
  });
}
