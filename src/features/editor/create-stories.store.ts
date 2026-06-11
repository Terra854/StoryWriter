/**
 * Owns client-side state transitions for Create stories. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type { CreateStoryResult } from './create-stories.types';

/**
 * Describes the Create Stories Store shape used by the Create stories workflow.
 */
interface CreateStoriesStore {
  lastCreated: CreateStoryResult | null;
  setLastCreated: (result: CreateStoryResult | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Create stories workflow.
 */
export const useCreateStoriesStore = create<CreateStoriesStore>((set) => ({
  lastCreated: null,
  setLastCreated: (result) => set({ lastCreated: result }),
}));
