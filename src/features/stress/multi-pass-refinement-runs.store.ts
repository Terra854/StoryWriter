/**
 * Owns client-side state transitions for Multi pass refinement runs. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  MultiPassRefinementRequest,
  MultiPassRefinementResult,
} from './multi-pass-refinement-runs.types';

/**
 * Performs the multi Pass Refinement Can Run operation used by the Multi pass refinement runs
 * workflow.
 */
export function multiPassRefinementCanRun(
  request: Partial<MultiPassRefinementRequest> | null,
): boolean {
  return Boolean(
    request?.output_dir?.trim() && (request.scenario || request.scenario_path?.trim()),
  );
}

/**
 * Performs the multi Pass Refinement Summary operation used by the Multi pass refinement runs
 * workflow.
 */
export function multiPassRefinementSummary(result: MultiPassRefinementResult | null): string {
  if (!result) return 'No refinement run loaded';
  return `${result.status} · ${result.completed_passes}/${result.total_passes} passes · delta ${result.quality_delta.toFixed(1)}`;
}

/**
 * Describes the Multi Pass Refinement Store shape used by the Multi pass refinement runs
 * workflow.
 */
interface MultiPassRefinementStore {
  loading: boolean;
  result: MultiPassRefinementResult | null;
  error: string | null;
  setLoading: (loading: boolean) => void;
  setResult: (result: MultiPassRefinementResult | null) => void;
  setError: (error: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Multi pass refinement runs workflow.
 */
export const useMultiPassRefinementStore = create<MultiPassRefinementStore>((set) => ({
  loading: false,
  result: null,
  error: null,
  setLoading: (loading) => set({ loading }),
  setResult: (result) => set({ result, error: null }),
  setError: (error) => set({ error }),
}));
