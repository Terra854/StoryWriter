/**
 * Defines TypeScript contracts for Accessibility basics. These shapes mirror backend
 * responses, project files, or shared UI state used by the workspace code.
 */
export type AccessibilityWorkflow = 'create' | 'open' | 'edit' | 'save' | 'search' | 'settings';

/**
 * Names the Accessibility Check Status contract so related code can share one typed shape.
 */
export type AccessibilityCheckStatus = 'pass' | 'warning' | 'fail';

/**
 * Describes the Accessibility Check shape used by the Accessibility basics workflow.
 */
export interface AccessibilityCheck {
  id: string;
  workflow: AccessibilityWorkflow;
  label: string;
  status: AccessibilityCheckStatus;
  recovery?: string;
}

/**
 * Describes the Accessibility Basics Report shape used by the Accessibility basics workflow.
 */
export interface AccessibilityBasicsReport {
  checks: AccessibilityCheck[];
  passCount: number;
  warningCount: number;
  failCount: number;
  ready: boolean;
}
