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
import {
  buildAccessibilityBasicsReport,
  coreAccessibilityChecks,
} from './accessibility-basics.store';

vi.mock('../../shared/api/tauriClient', () => ({
  invokeCommand: vi.fn().mockResolvedValue({
    checks: [
      {
        id: 'editor-label',
        workflow: 'edit',
        label: 'The manuscript editor exposes an accessible editing label.',
        status: 'pass',
      },
    ],
    pass_count: 1,
    warning_count: 0,
    fail_count: 0,
    ready: true,
  }),
}));

/**
 * Covers the behavior where the app builds a ready accessibility report for core workflows.
 */
it('builds a ready accessibility report for core workflows', () => {
  const report = buildAccessibilityBasicsReport(coreAccessibilityChecks());

  expect(report.ready).toBe(true);
  expect(report.failCount).toBe(0);
  expect(report.checks.map((check) => check.workflow)).toEqual([
    'create',
    'open',
    'edit',
    'save',
    'search',
    'settings',
  ]);
});

/**
 * Covers the behavior where the app renders accessibility readiness as a named status view.
 */
it('renders accessibility readiness as a named status view', () => {
  const report = buildAccessibilityBasicsReport(coreAccessibilityChecks());

  render(<AccessibilityBasicsView report={report} />);

  expect(screen.getByRole('region', { name: 'Accessibility basics' })).toHaveTextContent('6 pass');
  expect(
    screen.getByText('The manuscript editor exposes an accessible editing label.'),
  ).toBeInTheDocument();
});

/**
 * Covers the behavior where the app maps the Tauri command response into frontend report shape.
 */
it('maps the Tauri command response into frontend report shape', async () => {
  await expect(loadAccessibilityBasicsStatus()).resolves.toMatchObject({
    passCount: 1,
    warningCount: 0,
    failCount: 0,
    ready: true,
  });
});
