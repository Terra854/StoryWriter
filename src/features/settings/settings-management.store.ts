/**
 * Owns client-side state transitions for Settings management. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type { SettingsValues } from './settings-management.types';

/**
 * Describes the Settings Management Store shape used by the Settings management workflow.
 */
interface SettingsManagementStore {
  values: SettingsValues;
  warnings: string[];
  loaded: boolean;
  setValues: (values: SettingsValues) => void;
  setWarnings: (warnings: string[]) => void;
  markLoaded: () => void;
}

/**
 * Exposes the Zustand state and actions for the Settings management workflow.
 */
export const useSettingsManagementStore = create<SettingsManagementStore>((set) => ({
  values: {},
  warnings: [],
  loaded: false,
  setValues: (values) => set({ values }),
  setWarnings: (warnings) => set({ warnings }),
  markLoaded: () => set({ loaded: true }),
}));
