/**
 * Defines TypeScript contracts for Confirm destructive actions. These shapes mirror backend
 * responses, project files, or shared UI state used by the workspace code.
 */
export type DestructiveActionType =
  | 'deleteStory'
  | 'deleteDocument'
  | 'deleteWorldEntry'
  | 'deleteWorldCategory'
  | 'deleteModelProfile'
  | 'deleteRevision';

/**
 * Describes the Destructive Action Input shape used by the Confirm destructive actions
 * workflow.
 */
export interface DestructiveActionInput {
  type: DestructiveActionType;
  label: string;
  dirty?: boolean;
  childCount?: number;
}

/**
 * Describes the Destructive Action Confirmation shape used by the Confirm destructive actions
 * workflow.
 */
export interface DestructiveActionConfirmation {
  type: DestructiveActionType;
  title: string;
  message: string;
  confirmLabel: string;
  cancelLabel: string;
}
