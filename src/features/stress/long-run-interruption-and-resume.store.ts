/**
 * Owns client-side state transitions for Long run interruption and resume. Views use this
 * store so loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  LongRunResumeRequest,
  LongRunResumeResult,
} from './long-run-interruption-and-resume.types';

/**
 * Performs the long Run Resume Can Run operation used by the Long run interruption and resume
 * workflow.
 */
export function longRunResumeCanRun(request: Partial<LongRunResumeRequest> | null): boolean {
  return Boolean(
    request?.run_report_path?.trim() || (request?.output_dir?.trim() && request?.run_id?.trim()),
  );
}

/**
 * Performs the long Run Resume Summary operation used by the Long run interruption and resume
 * workflow.
 */
export function longRunResumeSummary(result: LongRunResumeResult | null): string {
  if (!result) return 'No resumable run loaded';
  return `${result.status} · ${result.completed_steps}/${result.total_steps} steps · ${result.resumed_from_step}`;
}

/**
 * Describes the Long Run Resume Store shape used by the Long run interruption and resume
 * workflow.
 */
interface LongRunResumeStore {
  loading: boolean;
  result: LongRunResumeResult | null;
  error: string | null;
  setLoading: (loading: boolean) => void;
  setResult: (result: LongRunResumeResult | null) => void;
  setError: (error: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Long run interruption and resume workflow.
 */
export const useLongRunResumeStore = create<LongRunResumeStore>((set) => ({
  loading: false,
  result: null,
  error: null,
  setLoading: (loading) => set({ loading }),
  setResult: (result) => set({ result, error: null }),
  setError: (error) => set({ error }),
}));
