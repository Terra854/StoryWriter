/**
 * Owns client-side state transitions for Context combination testing. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  ContextCombinationTestingRequest,
  ContextCombinationTestingResult,
} from './context-combination-testing.types';

/**
 * Performs the context Combination Can Run operation used by the Context combination testing
 * workflow.
 */
export function contextCombinationCanRun(
  request: Partial<ContextCombinationTestingRequest> | null,
): boolean {
  return Boolean(
    request?.output_dir?.trim() && (request.scenario || request.scenario_path?.trim()),
  );
}

/**
 * Performs the context Combination Summary operation used by the Context combination testing
 * workflow.
 */
export function contextCombinationSummary(result: ContextCombinationTestingResult | null): string {
  if (!result) return 'No context comparison loaded';
  return `${result.status} · ${result.completed_runs}/${result.total_combinations} combinations · best ${result.best_context_mode || 'n/a'}`;
}

/**
 * Describes the Context Combination Store shape used by the Context combination testing
 * workflow.
 */
interface ContextCombinationStore {
  loading: boolean;
  result: ContextCombinationTestingResult | null;
  error: string | null;
  setLoading: (loading: boolean) => void;
  setResult: (result: ContextCombinationTestingResult | null) => void;
  setError: (error: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Context combination testing workflow.
 */
export const useContextCombinationStore = create<ContextCombinationStore>((set) => ({
  loading: false,
  result: null,
  error: null,
  setLoading: (loading) => set({ loading }),
  setResult: (result) => set({ result, error: null }),
  setError: (error) => set({ error }),
}));
