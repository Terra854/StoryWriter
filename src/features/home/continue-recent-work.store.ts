/**
 * Owns client-side state transitions for Continue recent work. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type { ContinueRecentWorkState } from './continue-recent-work.types';

/**
 * Describes the Continue Recent Work Store shape used by the Continue recent work workflow.
 */
interface ContinueRecentWorkStore extends ContinueRecentWorkState {
  setWorkspaceState: (state: Partial<ContinueRecentWorkState>) => void;
}

/**
 * Exposes the Zustand state and actions for the Continue recent work workflow.
 */
export const useContinueRecentWorkStore = create<ContinueRecentWorkStore>((set) => ({
  workspace: null,
  activeDocument: null,
  dirty: false,
  saving: false,
  setWorkspaceState: (state) => set(state),
}));
