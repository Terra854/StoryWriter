/**
 * Owns client-side state transitions for Tool action parsing. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  ParsedToolAction,
  ToolActionParseResult,
  ToolActionParsingReport,
  ToolActionParsingViewModel,
} from './tool-action-parsing.types';

/**
 * Performs the summarize Tool Action Parsing operation used by the Tool action parsing
 * workflow.
 */
export function summarizeToolActionParsing(
  result: ToolActionParseResult | null,
  report: ToolActionParsingReport | null = null,
): ToolActionParsingViewModel {
  const reviewCount = result?.actions.filter((action) => action.review_required).length ?? 0;
  return {
    title: 'Tool action parsing',
    statusLabel: report?.status ?? result?.status ?? 'No response parsed',
    actionLabel: `${result?.action_count ?? 0} action${result?.action_count === 1 ? '' : 's'}`,
    validLabel: `${result?.valid_action_count ?? 0} valid`,
    reviewLabel: `${reviewCount} reviewable`,
    reportLabel: report?.report_path ?? 'No report written',
  };
}

/**
 * Performs the action Status Counts operation used by the Tool action parsing workflow.
 */
export function actionStatusCounts(actions: ParsedToolAction[]): Record<string, number> {
  return actions.reduce<Record<string, number>>((counts, action) => {
    counts[action.status] = (counts[action.status] ?? 0) + 1;
    return counts;
  }, {});
}

/**
 * Describes the Tool Action Parsing Store shape used by the Tool action parsing workflow.
 */
interface ToolActionParsingStore {
  loading: boolean;
  result: ToolActionParseResult | null;
  report: ToolActionParsingReport | null;
  error: string | null;
  setLoading: (loading: boolean) => void;
  setResult: (result: ToolActionParseResult | null) => void;
  setReport: (report: ToolActionParsingReport | null) => void;
  setError: (error: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Tool action parsing workflow.
 */
export const useToolActionParsingStore = create<ToolActionParsingStore>((set) => ({
  loading: false,
  result: null,
  report: null,
  error: null,
  setLoading: (loading) => set({ loading }),
  setResult: (result) => set({ result, error: null }),
  setReport: (report) => set({ report, error: null }),
  setError: (error) => set({ error }),
}));
