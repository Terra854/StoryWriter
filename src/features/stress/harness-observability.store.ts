/**
 * Owns client-side state transitions for Harness observability. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  HarnessObservabilityDiagnostic,
  HarnessObservabilityReport,
  HarnessObservabilityViewModel,
} from './harness-observability.types';

/**
 * Performs the summarize Harness Observability operation used by the Harness observability
 * workflow.
 */
export function summarizeHarnessObservability(
  report: HarnessObservabilityReport | null,
): HarnessObservabilityViewModel {
  const phaseCount = report?.phase_counts.length ?? 0;
  const diagnosticCount = report?.diagnostics.length ?? 0;
  return {
    title: 'Harness observability',
    statusLabel: report?.status ?? 'No trace loaded',
    eventLabel: `${report?.event_count ?? 0} event${report?.event_count === 1 ? '' : 's'}`,
    phaseLabel: `${phaseCount} phase${phaseCount === 1 ? '' : 's'}`,
    diagnosticLabel: `${diagnosticCount} diagnostic${diagnosticCount === 1 ? '' : 's'}`,
    reportLabel: report?.report_path ?? 'No report written',
  };
}

/**
 * Performs the diagnostic Severity Counts operation used by the Harness observability
 * workflow.
 */
export function diagnosticSeverityCounts(
  diagnostics: HarnessObservabilityDiagnostic[],
): Record<string, number> {
  return diagnostics.reduce<Record<string, number>>((counts, diagnostic) => {
    counts[diagnostic.severity] = (counts[diagnostic.severity] ?? 0) + 1;
    return counts;
  }, {});
}

/**
 * Describes the Harness Observability Store shape used by the Harness observability workflow.
 */
interface HarnessObservabilityStore {
  loading: boolean;
  report: HarnessObservabilityReport | null;
  error: string | null;
  setLoading: (loading: boolean) => void;
  setReport: (report: HarnessObservabilityReport | null) => void;
  setError: (error: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Harness observability workflow.
 */
export const useHarnessObservabilityStore = create<HarnessObservabilityStore>((set) => ({
  loading: false,
  report: null,
  error: null,
  setLoading: (loading) => set({ loading }),
  setReport: (report) => set({ report, error: null }),
  setError: (error) => set({ error }),
}));
