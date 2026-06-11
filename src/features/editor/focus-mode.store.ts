/**
 * Owns client-side state transitions for Focus mode. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { FocusModeBuildInput, FocusModeState } from './focus-mode.types';

/**
 * Performs the build Focus Mode State operation used by the Focus mode workflow.
 */
export function buildFocusModeState(input: FocusModeBuildInput): FocusModeState {
  const enabled = input.enabled && input.projectOpen;

  return {
    enabled,
    projectOpen: input.projectOpen,
    sidebarVisible: enabled ? false : input.layout.sidebarVisible,
    contextVisible: enabled ? false : input.layout.contextVisible,
    contextRevealMode: enabled ? false : input.layout.contextRevealMode,
    editorAvailable: input.activeDocument,
    exitLabel: enabled ? 'Exit focus mode' : 'Enter focus mode',
    disabledReason: input.projectOpen ? undefined : 'Open a project before using focus mode.',
  };
}

/**
 * Performs the focus Mode Feedback operation used by the Focus mode workflow.
 */
export function focusModeFeedback(state: FocusModeState): string {
  if (state.disabledReason) return state.disabledReason;
  return state.enabled ? 'Focus mode enabled' : 'Focus mode disabled';
}
