/**
 * Owns client-side state transitions for Edit manuscript text. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type { EditManuscriptTextResult } from './edit-manuscript-text.types';

/**
 * Describes the Edit Manuscript Text Store shape used by the Edit manuscript text workflow.
 */
interface EditManuscriptTextStore {
  lastSaved: EditManuscriptTextResult | null;
  setLastSaved: (result: EditManuscriptTextResult | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Edit manuscript text workflow.
 */
export const useEditManuscriptTextStore = create<EditManuscriptTextStore>((set) => ({
  lastSaved: null,
  setLastSaved: (result) => set({ lastSaved: result }),
}));
