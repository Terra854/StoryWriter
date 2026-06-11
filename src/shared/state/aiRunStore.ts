/**
 * Defines shared frontend state for Ai Run Store. Centralizing this state prevents feature
 * views from duplicating cross-workspace coordination.
 */
import { create } from 'zustand';

/**
 * Describes the Ai Run Store shape used by the Ai Run Store workflow.
 */
interface AiRunStore {
  activeRunId: string | null;
  running: boolean;
  setActiveRun: (id: string | null, running: boolean) => void;
}

/**
 * Exposes the Zustand state and actions for the Ai Run Store workflow.
 */
export const useAiRunStore = create<AiRunStore>((set) => ({
  activeRunId: null,
  running: false,
  setActiveRun: (activeRunId, running) => set({ activeRunId, running }),
}));
