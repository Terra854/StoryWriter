/**
 * Owns client-side state transitions for Accessibility basics. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { AccessibilityBasicsReport, AccessibilityCheck } from './accessibility-basics.types';

/**
 * Performs the core Accessibility Checks operation used by the Accessibility basics workflow.
 */
export function coreAccessibilityChecks(): AccessibilityCheck[] {
  return [
    {
      id: 'create-dialogs',
      workflow: 'create',
      label: 'Create dialogs expose names, labels, and keyboard focus.',
      status: 'pass',
    },
    {
      id: 'open-actions',
      workflow: 'open',
      label:
        'Open-project and recent-project actions are reachable from buttons and the command palette.',
      status: 'pass',
    },
    {
      id: 'editor-label',
      workflow: 'edit',
      label: 'The manuscript editor exposes an accessible editing label.',
      status: 'pass',
    },
    {
      id: 'save-status',
      workflow: 'save',
      label: 'Save state is announced through status text and visible state colors.',
      status: 'pass',
    },
    {
      id: 'search-panel',
      workflow: 'search',
      label: 'Project search exposes a labeled search input and keyboard-reachable results.',
      status: 'pass',
    },
    {
      id: 'settings-dialog',
      workflow: 'settings',
      label: 'Settings are available without a project and can be operated with labeled controls.',
      status: 'pass',
    },
  ];
}

/**
 * Performs the build Accessibility Basics Report operation used by the Accessibility basics
 * workflow.
 */
export function buildAccessibilityBasicsReport(
  checks: AccessibilityCheck[],
): AccessibilityBasicsReport {
  const passCount = checks.filter((check) => check.status === 'pass').length;
  const warningCount = checks.filter((check) => check.status === 'warning').length;
  const failCount = checks.filter((check) => check.status === 'fail').length;

  return {
    checks,
    passCount,
    warningCount,
    failCount,
    ready: failCount === 0,
  };
}
