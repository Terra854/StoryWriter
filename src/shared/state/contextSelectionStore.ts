/**
 * Defines shared frontend state for Context Selection Store. Centralizing this state prevents
 * feature views from duplicating cross-workspace coordination.
 */
import { create } from 'zustand';

/**
 * Describes the Context Selection Store shape used by the Context Selection Store workflow.
 */
interface ContextSelectionStore {
  pinnedEntryIds: string[];
  setPinnedEntryIds: (ids: string[]) => void;
}

/**
 * Exposes the Zustand state and actions for the Context Selection Store workflow.
 */
export const useContextSelectionStore = create<ContextSelectionStore>((set) => ({
  pinnedEntryIds: [],
  setPinnedEntryIds: (pinnedEntryIds) => set({ pinnedEntryIds }),
}));
