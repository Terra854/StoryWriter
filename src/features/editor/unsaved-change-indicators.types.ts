/**
 * Defines TypeScript contracts for Unsaved change indicators. These shapes mirror backend
 * responses, project files, or shared UI state used by the editor code.
 */
export type UnsavedChangeStatus = 'clean' | 'dirty' | 'saving';

/**
 * Describes the Unsaved Change Indicator Input shape used by the Unsaved change indicators
 * workflow.
 */
export interface UnsavedChangeIndicatorInput {
  documentId: string | null;
  title: string;
  dirty: boolean;
  saving: boolean;
  wordCount: number;
}

/**
 * Describes the Unsaved Change Indicator shape used by the Unsaved change indicators workflow.
 */
export interface UnsavedChangeIndicator {
  status: UnsavedChangeStatus;
  label: string;
  tabBadge: string | null;
  titleSuffix: string;
  canSave: boolean;
  ariaLabel: string;
}
