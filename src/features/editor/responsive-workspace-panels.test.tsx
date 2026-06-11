/**
 * Tests Responsive workspace panels behavior for the editor feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Responsive Workspace Panels.
 */
import { expect, it, vi } from 'vitest';

import {
  reconcileResponsiveWorkspacePanels,
  responsivePanelModeForWidth,
  responsivePanelModeFromWindow,
  responsiveWorkspacePanelsFeedback,
} from './responsive-workspace-panels.store';

/**
 * Covers the behavior where the app classifies workspace panel breakpoints.
 */
it('classifies workspace panel breakpoints', () => {
  expect(responsivePanelModeForWidth(1366)).toBe('wide');
  expect(responsivePanelModeForWidth(1180)).toBe('medium');
  expect(responsivePanelModeForWidth(920)).toBe('compact');
});

/**
 * Covers the behavior where the app allows both side panels on wide windows.
 */
it('allows both side panels on wide windows', () => {
  const state = reconcileResponsiveWorkspacePanels({
    viewportWidth: 1440,
    projectOpen: true,
    focusMode: false,
    sidebarVisible: true,
    contextVisible: true,
    contextRevealMode: false,
  });

  expect(state).toMatchObject({
    mode: 'wide',
    allowBothPanels: true,
    sidebarVisible: true,
    contextVisible: true,
    rightPanelReachable: true,
  });
});

/**
 * Covers the behavior where the app keeps only the preferred panel visible in compact layouts.
 */
it('keeps only the preferred panel visible in compact layouts', () => {
  const state = reconcileResponsiveWorkspacePanels({
    viewportWidth: 800,
    projectOpen: true,
    focusMode: false,
    sidebarVisible: true,
    contextVisible: true,
    contextRevealMode: false,
    preferredPanel: 'context',
  });

  expect(state).toMatchObject({
    mode: 'compact',
    allowBothPanels: false,
    sidebarVisible: false,
    contextVisible: true,
    contextRevealMode: true,
    rightPanelReachable: true,
  });
  expect(responsiveWorkspacePanelsFeedback(state)).toBe('Right panel shown in compact layout');
});

/**
 * Covers the behavior where the app reads runtime breakpoints from matchMedia when available.
 */
it('reads runtime breakpoints from matchMedia when available', () => {
  const matchMedia = vi.fn((query: string) => ({
    matches: query.includes('1180px'),
    media: query,
  }));

  expect(responsivePanelModeFromWindow({ matchMedia } as unknown as Window)).toBe('medium');
});
