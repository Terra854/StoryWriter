/**
 * Owns client-side state transitions for Create chapters. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type { CreateChapterResult } from './create-chapters.types';

/**
 * Describes the Create Chapters Store shape used by the Create chapters workflow.
 */
interface CreateChaptersStore {
  lastCreated: CreateChapterResult | null;
  setLastCreated: (result: CreateChapterResult | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Create chapters workflow.
 */
export const useCreateChaptersStore = create<CreateChaptersStore>((set) => ({
  lastCreated: null,
  setLastCreated: (result) => set({ lastCreated: result }),
}));
