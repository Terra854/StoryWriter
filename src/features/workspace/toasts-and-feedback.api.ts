/**
 * Wraps Tauri command calls for Toasts and feedback. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { FeedbackRequest, FeedbackToast } from './toasts-and-feedback.types';

/**
 * Describes the Feedback Event Response shape used by the Toasts and feedback workflow.
 */
export interface FeedbackEventResponse {
  toast: FeedbackToast;
  ariaLive: 'polite' | 'assertive';
}

/**
 * Performs the normalize Feedback Event operation used by the Toasts and feedback workflow.
 */
export function normalizeFeedbackEvent(request: FeedbackRequest) {
  return invokeCommand<FeedbackEventResponse>('feedback_event_status', {
    request: {
      message: request.message,
      tone: request.tone,
      icon: request.icon,
      recovery: request.recovery,
      ttl_ms: request.ttlMs,
    },
  });
}
