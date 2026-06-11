/**
 * Owns client-side state transitions for Edit story metadata. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type { EditStoryMetadataResult } from './edit-story-metadata.types';

/**
 * Describes the Edit Story Metadata Store shape used by the Edit story metadata workflow.
 */
interface EditStoryMetadataStore {
  lastUpdated: EditStoryMetadataResult | null;
  setLastUpdated: (result: EditStoryMetadataResult | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Edit story metadata workflow.
 */
export const useEditStoryMetadataStore = create<EditStoryMetadataStore>((set) => ({
  lastUpdated: null,
  setLastUpdated: (result) => set({ lastUpdated: result }),
}));
