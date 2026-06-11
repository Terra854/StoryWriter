/**
 * Defines shared frontend state for App Store. Centralizing this state prevents feature views
 * from duplicating cross-workspace coordination.
 */
import { create } from 'zustand';

import type { UiPanelState } from 'src/shared/types/uiState';

/**
 * Describes the App Store State shape used by the App Store workflow.
 */
interface AppStoreState {
  ui: UiPanelState;
  updateUi: (ui: Partial<UiPanelState>) => void;
}

/**
 * Exposes the Zustand state and actions for the App Store workflow.
 */
export const useSharedAppStore = create<AppStoreState>((set) => ({
  ui: {
    activeMode: 'files',
    sidebarVisible: true,
    contextVisible: true,
    statusVisible: true,
    focusMode: false,
  },
  updateUi: (ui) => set((state) => ({ ui: { ...state.ui, ...ui } })),
}));
