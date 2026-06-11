/**
 * Owns client-side state transitions for Quality regression tracking. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  QualityRegressionTrackingRequest,
  QualityRegressionTrackingResult,
} from './quality-regression-tracking.types';

/**
 * Performs the quality Regression Can Run operation used by the Quality regression tracking
 * workflow.
 */
export function qualityRegressionCanRun(
  request: Partial<QualityRegressionTrackingRequest> | null,
): boolean {
  return Boolean(
    request?.baseline_run_report_path?.trim() && request?.candidate_run_report_path?.trim(),
  );
}

/**
 * Performs the quality Regression Summary operation used by the Quality regression tracking
 * workflow.
 */
export function qualityRegressionSummary(result: QualityRegressionTrackingResult | null): string {
  if (!result) return 'No regression comparison loaded';
  return `${result.status} · quality ${result.quality_score_delta.toFixed(1)} · continuity ${result.continuity_delta}`;
}

/**
 * Describes the Quality Regression Store shape used by the Quality regression tracking
 * workflow.
 */
interface QualityRegressionStore {
  loading: boolean;
  result: QualityRegressionTrackingResult | null;
  error: string | null;
  setLoading: (loading: boolean) => void;
  setResult: (result: QualityRegressionTrackingResult | null) => void;
  setError: (error: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Quality regression tracking workflow.
 */
export const useQualityRegressionStore = create<QualityRegressionStore>((set) => ({
  loading: false,
  result: null,
  error: null,
  setLoading: (loading) => set({ loading }),
  setResult: (result) => set({ result, error: null }),
  setError: (error) => set({ error }),
}));
