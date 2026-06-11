/**
 * Defines shared frontend state for Settings Store. Centralizing this state prevents feature
 * views from duplicating cross-workspace coordination.
 */
import { create } from 'zustand';

import type { UserPreference } from 'src/shared/types/searchPreferences';

/**
 * Describes the Settings Store shape used by the Settings Store workflow.
 */
interface SettingsStore {
  preferences: UserPreference;
  updatePreferences: (preferences: Partial<UserPreference>) => void;
}

/**
 * Exposes the Zustand state and actions for the Settings Store workflow.
 */
export const useSettingsStore = create<SettingsStore>((set) => ({
  preferences: {
    theme: 'dark',
    density: 'comfortable',
    proseFont: 'serif',
    panelVisibility: ['files', 'context', 'status'],
  },
  updatePreferences: (preferences) =>
    set((state) => ({ preferences: { ...state.preferences, ...preferences } })),
}));
