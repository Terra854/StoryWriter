/**
 * Owns client-side state transitions for Open existing project. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

/**
 * Describes the Open Existing Project Store shape used by the Open existing project workflow.
 */
interface OpenExistingProjectStore {
  openingPath: string | null;
  setOpeningPath: (openingPath: string | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Open existing project workflow.
 */
export const useOpenExistingProjectStore = create<OpenExistingProjectStore>((set) => ({
  openingPath: null,
  setOpeningPath: (openingPath) => set({ openingPath }),
}));
