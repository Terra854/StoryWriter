/**
 * Owns client-side state transitions for Confirm destructive actions. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type {
  DestructiveActionConfirmation,
  DestructiveActionInput,
} from './confirm-destructive-actions.types';

/**
 * Performs the build Destructive Action Confirmation operation used by the Confirm destructive
 * actions workflow.
 */
export function buildDestructiveActionConfirmation(
  input: DestructiveActionInput,
): DestructiveActionConfirmation {
  const label = input.label.trim() || 'Untitled';
  if (input.type === 'deleteStory') {
    return {
      type: input.type,
      title: 'Delete story?',
      message: input.dirty
        ? `Save or discard changes in the open chapters of "${label}" before deleting it.`
        : `Delete "${label}" and all of its chapters? Recover the saved copy from Story → Restore deleted work.`,
      confirmLabel: 'Delete story',
      cancelLabel: 'Cancel',
    };
  }
  if (input.type === 'deleteDocument') {
    return {
      type: input.type,
      title: 'Delete document?',
      message: input.dirty
        ? `Save or discard changes to "${label}" before deleting it.`
        : `Delete "${label}"? Recover the saved copy from Story → Restore deleted work.`,
      confirmLabel: 'Delete document',
      cancelLabel: 'Cancel',
    };
  }
  if (input.type === 'deleteWorldEntry') {
    return {
      type: input.type,
      title: 'Delete world entry?',
      message: input.dirty
        ? `Save or discard changes to "${label}" before deleting it.`
        : `Delete "${label}"? Recover the saved copy from Story → Restore deleted work.`,
      confirmLabel: 'Delete entry',
      cancelLabel: 'Cancel',
    };
  }
  if (input.type === 'deleteWorldCategory') {
    const childCount = input.childCount || 0;
    return {
      type: input.type,
      title: 'Delete category?',
      message:
        childCount > 0
          ? `Cannot delete "${label}" while ${childCount} ${childCount === 1 ? 'entry uses' : 'entries use'} it. Reassign or delete those entries first.`
          : `Delete category "${label}"? This cannot be undone until categories are saved.`,
      confirmLabel: childCount > 0 ? 'Keep category' : 'Delete category',
      cancelLabel: 'Cancel',
    };
  }
  if (input.type === 'deleteModelProfile') {
    return {
      type: input.type,
      title: 'Delete model profile?',
      message: `Delete model profile "${label}"? This cannot be undone.`,
      confirmLabel: 'Delete profile',
      cancelLabel: 'Cancel',
    };
  }
  return {
    type: input.type,
    title: 'Delete revision?',
    message: `Delete revision "${label}"? This cannot be undone.`,
    confirmLabel: 'Delete revision',
    cancelLabel: 'Cancel',
  };
}
