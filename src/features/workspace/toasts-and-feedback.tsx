/**
 * Renders the Toasts and feedback interface for the workspace feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { FeedbackToast } from './toasts-and-feedback.types';

/**
 * Describes the Toasts And Feedback View Props shape used by the Toasts and feedback workflow.
 */
interface ToastsAndFeedbackViewProps {
  toasts: FeedbackToast[];
}

/**
 * Renders or coordinates Toasts And Feedback View for the Toasts and feedback UI flow.
 */
export function ToastsAndFeedbackView({ toasts }: ToastsAndFeedbackViewProps) {
  if (toasts.length === 0) return null;

  return (
    <div className="feedback-list" aria-label="Recent feedback">
      {toasts.map((toast) => (
        <div key={toast.id} data-tone={toast.tone}>
          {toast.message}
        </div>
      ))}
    </div>
  );
}
