/**
 * Owns client-side state transitions for Platform neutral title bar. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type { PlatformNeutralTitleBarState } from './platform-neutral-title-bar.types';

/**
 * Exposes the Zustand state and actions for the Platform neutral title bar workflow.
 */
export const usePlatformNeutralTitleBarStore = create<PlatformNeutralTitleBarState>(() => ({
  decorativeTrafficLights: 0,
  usesPlatformNeutralSpacer: true,
}));
