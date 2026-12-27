/**
 * Tests Confirm destructive actions behavior for the workspace feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app workspace shell frontend behavior for Confirm Destructive Actions.
 */
import { expect, it } from 'vitest';

import { buildDestructiveActionConfirmation } from './confirm-destructive-actions.store';

/**
 * Covers the behavior where the app builds explicit confirmations for destructive document actions.
 */
it('builds explicit confirmations for destructive document actions', () => {
  expect(
    buildDestructiveActionConfirmation({
      type: 'deleteDocument',
      label: 'Chapter 1',
      dirty: true,
    }),
  ).toMatchObject({
    title: 'Delete document?',
    message: 'Save or discard changes to "Chapter 1" before deleting it.',
    confirmLabel: 'Delete document',
  });
});

/** Clean deletes identify the recovery action without promising to save any edits. */
it.each(['deleteStory', 'deleteDocument', 'deleteWorldEntry'] as const)(
  'explains how to recover %s',
  (type) => {
    expect(buildDestructiveActionConfirmation({ type, label: 'Arrival' }).message).toContain(
      'Story → Restore deleted work',
    );
  },
);

/**
 * Covers the behavior where the app blocks category deletion copy when entries still use the category.
 */
it('blocks category deletion copy when entries still use the category', () => {
  expect(
    buildDestructiveActionConfirmation({
      type: 'deleteWorldCategory',
      label: 'Character',
      childCount: 2,
    }),
  ).toMatchObject({
    title: 'Delete category?',
    message:
      'Cannot delete "Character" while 2 entries use it. Reassign or delete those entries first.',
    confirmLabel: 'Keep category',
  });
});
