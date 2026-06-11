/**
 * Defines TypeScript contracts for Toasts and feedback. These shapes mirror backend responses,
 * project files, or shared UI state used by the workspace code.
 */
export type FeedbackTone = 'info' | 'success' | 'warning' | 'error';

/**
 * Describes the Feedback Request shape used by the Toasts and feedback workflow.
 */
export interface FeedbackRequest {
  message: string;
  tone?: FeedbackTone;
  icon?: string;
  recovery?: string[];
  ttlMs?: number;
}

/**
 * Describes the Feedback Toast shape used by the Toasts and feedback workflow.
 */
export interface FeedbackToast {
  id: string;
  message: string;
  tone: FeedbackTone;
  icon?: string;
  recovery: string[];
  ttlMs: number;
  createdAt: number;
}
