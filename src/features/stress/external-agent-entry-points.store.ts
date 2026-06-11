/**
 * Owns client-side state transitions for External agent entry points. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  ExternalAgentHarnessRequest,
  ExternalAgentHarnessResult,
  ExternalAgentHarnessViewModel,
} from './external-agent-entry-points.types';

/**
 * Performs the external Agent Harness Can Run operation used by the External agent entry
 * points workflow.
 */
export function externalAgentHarnessCanRun(
  request: Partial<ExternalAgentHarnessRequest> | null,
): boolean {
  if (!request) return false;
  return Boolean(request.output_dir?.trim() && (request.scenario || request.scenario_path?.trim()));
}

/**
 * Performs the external Agent Harness Disabled Reason operation used by the External agent
 * entry points workflow.
 */
export function externalAgentHarnessDisabledReason(
  request: Partial<ExternalAgentHarnessRequest> | null,
): string | null {
  if (!request?.output_dir?.trim()) {
    return 'Choose an output directory before running the external agent harness.';
  }
  if (!request.scenario && !request.scenario_path?.trim()) {
    return 'Choose a scenario fixture or provide inline scenario data.';
  }
  return null;
}

/**
 * Performs the summarize External Agent Harness Result operation used by the External agent
 * entry points workflow.
 */
export function summarizeExternalAgentHarnessResult(
  result: ExternalAgentHarnessResult | null,
): ExternalAgentHarnessViewModel {
  if (!result) {
    return {
      title: 'External agent harness',
      statusLabel: 'No run loaded',
      projectLabel: 'No test project created',
      workflowLabel: 'No workflow results collected',
      reportLabel: 'No report written',
    };
  }

  const workflowCount = result.workflow_results.length;
  const documentCount = result.created.document_ids.length;
  const entryCount = result.created.entry_ids.length;

  return {
    title: 'External agent harness',
    statusLabel: result.status,
    projectLabel: `${documentCount} documents · ${entryCount} world entries`,
    workflowLabel: `${workflowCount} workflow${workflowCount === 1 ? '' : 's'} collected`,
    reportLabel: result.report_path,
  };
}

/**
 * Describes the External Agent Harness Store shape used by the External agent entry points
 * workflow.
 */
interface ExternalAgentHarnessStore {
  loading: boolean;
  result: ExternalAgentHarnessResult | null;
  error: string | null;
  setLoading: (loading: boolean) => void;
  setResult: (result: ExternalAgentHarnessResult | null) => void;
  setError: (error: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the External agent entry points workflow.
 */
export const useExternalAgentHarnessStore = create<ExternalAgentHarnessStore>((set) => ({
  loading: false,
  result: null,
  error: null,
  setLoading: (loading) => set({ loading }),
  setResult: (result) => set({ result, error: null }),
  setError: (error) => set({ error }),
}));
