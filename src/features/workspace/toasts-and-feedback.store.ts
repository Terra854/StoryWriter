/**
 * Owns client-side state transitions for Toasts and feedback. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { FeedbackRequest, FeedbackToast, FeedbackTone } from './toasts-and-feedback.types';

/**
 * Stores the DEFAULT TTL MS value used by the Toasts and feedback workflow.
 */
const DEFAULT_TTL_MS: Record<FeedbackTone, number> = {
  success: 2400,
  info: 3000,
  warning: 4200,
  error: 6200,
};

/**
 * Stores the DEFAULT ICONS value used by the Toasts and feedback workflow.
 */
const DEFAULT_ICONS: Record<FeedbackTone, string> = {
  success: 'check',
  info: 'info',
  warning: 'info',
  error: 'x',
};

let toastSequence = 0;

/**
 * Performs the create Feedback Toast operation used by the Toasts and feedback workflow.
 */
export function createFeedbackToast(input: FeedbackRequest): FeedbackToast {
  const tone = normalizeFeedbackTone(input.tone);
  const message = normalizeFeedbackMessage(input.message);
  const createdAt = Date.now();
  toastSequence += 1;

  return {
    id: `${createdAt.toString(36)}-${toastSequence.toString(36)}`,
    message: message || fallbackMessageForTone(tone),
    tone,
    icon: input.icon || DEFAULT_ICONS[tone],
    recovery: (input.recovery || []).map(normalizeFeedbackMessage).filter(Boolean),
    ttlMs: input.ttlMs && input.ttlMs > 0 ? input.ttlMs : DEFAULT_TTL_MS[tone],
    createdAt,
  };
}

/**
 * Performs the normalize Feedback Message operation used by the Toasts and feedback workflow.
 */
export function normalizeFeedbackMessage(message: unknown): string {
  return String(message ?? '')
    .replace(/\s+/g, ' ')
    .trim();
}

/**
 * Performs the normalize Feedback Tone operation used by the Toasts and feedback workflow.
 */
export function normalizeFeedbackTone(tone: unknown): FeedbackTone {
  if (tone === 'success' || tone === 'warning' || tone === 'error' || tone === 'info') {
    return tone;
  }
  return 'info';
}

/**
 * Performs the feedback From Error operation used by the Toasts and feedback workflow.
 */
export function feedbackFromError(error: unknown, fallbackMessage: string): FeedbackRequest {
  if (error instanceof Error && error.message) {
    return { message: error.message, tone: 'error' };
  }
  const message = normalizeFeedbackMessage(error);
  return { message: message || fallbackMessage, tone: 'error' };
}

/**
 * Performs the fallback Message For Tone operation used by the Toasts and feedback workflow.
 */
function fallbackMessageForTone(tone: FeedbackTone) {
  switch (tone) {
    case 'success':
      return 'Done.';
    case 'warning':
      return 'Action needs attention.';
    case 'error':
      return 'Action failed.';
    default:
      return 'Action unavailable.';
  }
}
