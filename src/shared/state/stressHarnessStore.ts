/**
 * Defines shared frontend state for Stress Harness Store. Centralizing this state prevents
 * feature views from duplicating cross-workspace coordination.
 */
import { create } from 'zustand';

import type { StressRunSummary } from 'src/shared/types/stressHarness';

/**
 * Describes the Stress Harness Store shape used by the Stress Harness Store workflow.
 */
interface StressHarnessStore {
  runs: StressRunSummary[];
  setRuns: (runs: StressRunSummary[]) => void;
}

/**
 * Exposes the Zustand state and actions for the Stress Harness Store workflow.
 */
export const useStressHarnessStore = create<StressHarnessStore>((set) => ({
  runs: [],
  setRuns: (runs) => set({ runs }),
}));
