/**
 * Owns client-side state transitions for Responsive workspace panels. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type {
  ResponsiveWorkspacePanelMode,
  ResponsiveWorkspacePanelsInput,
  ResponsiveWorkspacePanelsState,
} from './responsive-workspace-panels.types';

/**
 * Stores the RESPONSIVE WORKSPACE PANEL BREAKPOINTS value used by the Responsive workspace
 * panels workflow.
 */
export const RESPONSIVE_WORKSPACE_PANEL_BREAKPOINTS = {
  compactMax: 920,
  mediumMax: 1180,
} as const;

/**
 * Performs the responsive Panel Mode For Width operation used by the Responsive workspace
 * panels workflow.
 */
export function responsivePanelModeForWidth(width: number): ResponsiveWorkspacePanelMode {
  if (width <= RESPONSIVE_WORKSPACE_PANEL_BREAKPOINTS.compactMax) return 'compact';
  if (width <= RESPONSIVE_WORKSPACE_PANEL_BREAKPOINTS.mediumMax) return 'medium';
  return 'wide';
}

/**
 * Performs the responsive Panel Mode From Window operation used by the Responsive workspace
 * panels workflow.
 */
export function responsivePanelModeFromWindow(
  win: Pick<Window, 'matchMedia'> | undefined = typeof window === 'undefined' ? undefined : window,
): ResponsiveWorkspacePanelMode {
  if (!win || typeof win.matchMedia !== 'function') return 'wide';
  if (
    win.matchMedia(`(max-width: ${RESPONSIVE_WORKSPACE_PANEL_BREAKPOINTS.compactMax}px)`).matches
  ) {
    return 'compact';
  }
  if (
    win.matchMedia(`(max-width: ${RESPONSIVE_WORKSPACE_PANEL_BREAKPOINTS.mediumMax}px)`).matches
  ) {
    return 'medium';
  }
  return 'wide';
}

/**
 * Performs the reconcile Responsive Workspace Panels operation used by the Responsive
 * workspace panels workflow.
 */
export function reconcileResponsiveWorkspacePanels(
  input: ResponsiveWorkspacePanelsInput,
): ResponsiveWorkspacePanelsState {
  const mode =
    input.mode ?? responsivePanelModeForWidth(input.viewportWidth ?? Number.MAX_SAFE_INTEGER);
  const allowBothPanels = mode === 'wide';
  const disabledReason = input.projectOpen
    ? undefined
    : 'Open a project before changing workspace panels.';

  if (!input.projectOpen || input.focusMode) {
    return {
      mode,
      allowBothPanels,
      sidebarVisible: input.focusMode ? false : input.sidebarVisible,
      contextVisible: input.focusMode ? false : input.contextVisible,
      contextRevealMode: input.focusMode ? false : input.contextRevealMode,
      rightPanelReachable: input.projectOpen,
      bodyClassName: `responsive-${mode}`,
      disabledReason,
    };
  }

  if (allowBothPanels) {
    return {
      mode,
      allowBothPanels,
      sidebarVisible: input.sidebarVisible,
      contextVisible: input.contextVisible,
      contextRevealMode: input.contextRevealMode,
      rightPanelReachable: true,
      bodyClassName: `responsive-${mode}`,
    };
  }

  if (input.sidebarVisible && input.contextVisible) {
    const preferContext = input.preferredPanel === 'context' || input.contextRevealMode;
    return {
      mode,
      allowBothPanels,
      sidebarVisible: !preferContext,
      contextVisible: preferContext,
      contextRevealMode: preferContext,
      rightPanelReachable: true,
      bodyClassName: `responsive-${mode}`,
    };
  }

  return {
    mode,
    allowBothPanels,
    sidebarVisible: input.sidebarVisible,
    contextVisible: input.contextVisible,
    contextRevealMode: input.contextVisible ? true : false,
    rightPanelReachable: true,
    bodyClassName: `responsive-${mode}`,
  };
}

/**
 * Performs the responsive Workspace Panels Feedback operation used by the Responsive workspace
 * panels workflow.
 */
export function responsiveWorkspacePanelsFeedback(state: ResponsiveWorkspacePanelsState): string {
  if (state.disabledReason) return state.disabledReason;
  if (!state.allowBothPanels && state.contextVisible) return 'Right panel shown in compact layout';
  if (!state.allowBothPanels && state.sidebarVisible) return 'Left panel shown in compact layout';
  return 'Workspace panels fit the current window';
}
