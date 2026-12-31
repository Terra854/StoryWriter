/**
 * Tests Accessibility basics behavior for the workspace feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app workspace shell frontend behavior for Accessibility Basics.
 */
import { render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { AccessibilityBasicsView } from './accessibility-basics';
import { loadAccessibilityBasicsStatus } from './accessibility-basics.api';
import { accessibilityGuidance } from './accessibility-basics.store';

vi.mock('../../shared/api/tauriClient', () => ({
  invokeCommand: vi.fn().mockResolvedValue({
    checks: [],
    pass_count: 0,
    warning_count: 0,
    fail_count: 0,
    ready: false,
  }),
}));

/** The visible guide must not present unmeasured workflows as certified results. */
it('offers manual guidance for each core workflow without claiming a test ran', () => {
  expect(accessibilityGuidance.map((item) => item.workflow)).toEqual([
    'create',
    'open',
    'edit',
    'save',
    'search',
    'settings',
  ]);
  render(<AccessibilityBasicsView />);
  const guide = screen.getByRole('region', { name: 'Accessibility basics' });
  expect(guide).toHaveTextContent('manual checks');
  expect(guide).not.toHaveTextContent(/\d+ pass|\d+ warning|\d+ failure/i);
  expect(screen.getAllByRole('listitem')).toHaveLength(6);
});

/**
 * Covers the behavior where the app maps the Tauri command response into frontend report shape.
 */
it('retains the unassessed state from the native compatibility command', async () => {
  await expect(loadAccessibilityBasicsStatus()).resolves.toMatchObject({
    passCount: 0,
    warningCount: 0,
    failCount: 0,
    ready: false,
  });
});
