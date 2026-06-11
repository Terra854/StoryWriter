/**
 * Tests Toasts and feedback behavior for the workspace feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app workspace shell frontend behavior for Toasts And Feedback.
 */
import { expect, it } from 'vitest';

import {
  createFeedbackToast,
  feedbackFromError,
  normalizeFeedbackMessage,
  normalizeFeedbackTone,
} from './toasts-and-feedback.store';

/**
 * Covers the behavior where the app normalizes concise feedback messages before display.
 */
it('normalizes concise feedback messages before display', () => {
  expect(normalizeFeedbackMessage('  Saved\n\nChapter 1  ')).toBe('Saved Chapter 1');
  expect(normalizeFeedbackTone('bad-tone')).toBe('info');
});

/**
 * Covers the behavior where the app assigns stable tone metadata, icon, and lifetime for toasts.
 */
it('assigns stable tone metadata, icon, and lifetime for toasts', () => {
  const toast = createFeedbackToast({
    message: 'Saved Chapter 1',
    tone: 'success',
  });

  expect(toast).toMatchObject({
    message: 'Saved Chapter 1',
    tone: 'success',
    icon: 'check',
    ttlMs: 2400,
    recovery: [],
  });
  expect(toast.id).toMatch(/-/);
});

/**
 * Covers the behavior where the app keeps failed action feedback visible long enough to read.
 */
it('keeps failed action feedback visible long enough to read', () => {
  const toast = createFeedbackToast({
    message: 'Could not save the current document.',
    tone: 'error',
    recovery: ['Check that the project folder is still available.'],
  });

  expect(toast.tone).toBe('error');
  expect(toast.ttlMs).toBeGreaterThan(5000);
  expect(toast.recovery).toEqual(['Check that the project folder is still available.']);
});

/**
 * Covers the behavior where the app maps unknown errors into an actionable feedback request.
 */
it('maps unknown errors into an actionable feedback request', () => {
  expect(feedbackFromError(new Error('Disk is unavailable'), 'Save failed')).toMatchObject({
    message: 'Disk is unavailable',
    tone: 'error',
  });
  expect(feedbackFromError('', 'Save failed')).toMatchObject({
    message: 'Save failed',
    tone: 'error',
  });
});
