/**
 * Owns client-side state transitions for Batch stress testing. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  BatchStressTestingRequest,
  BatchStressTestingResult,
} from './batch-stress-testing.types';

/**
 * Performs the batch Stress Can Run operation used by the Batch stress testing workflow.
 */
export function batchStressCanRun(request: Partial<BatchStressTestingRequest> | null): boolean {
  const scenarioCount =
    (request?.suite?.scenarios?.length || 0) + (request?.suite?.scenario_paths?.length || 0);
  return Boolean(
    request?.output_dir?.trim() && request?.suite?.suite_id?.trim() && scenarioCount > 0,
  );
}

/**
 * Performs the batch Stress Summary operation used by the Batch stress testing workflow.
 */
export function batchStressSummary(result: BatchStressTestingResult | null): string {
  if (!result) return 'No batch run loaded';
  return `${result.status} · ${result.completed_runs}/${result.total_runs} runs · score ${result.aggregate_quality_score.toFixed(1)}`;
}

/**
 * Describes the Batch Stress Store shape used by the Batch stress testing workflow.
 */
interface BatchStressStore {
  loading: boolean;
  result: BatchStressTestingResult | null;
  error: string | null;
  setLoading: (loading: boolean) => void;
  setResult: (result: BatchStressTestingResult | null) => void;
  setError: (error: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Batch stress testing workflow.
 */
export const useBatchStressStore = create<BatchStressStore>((set) => ({
  loading: false,
  result: null,
  error: null,
  setLoading: (loading) => set({ loading }),
  setResult: (result) => set({ result, error: null }),
  setError: (error) => set({ error }),
}));
