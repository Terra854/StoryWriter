/**
 * Tests Multiple document tabs behavior for the editor feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Multiple Document Tabs.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { DirtyDocumentCloseDialog } from './multiple-document-tabs';
import {
  adjacentOpenDocumentTabId,
  closeOpenDocumentTabKeepingActive,
  closeOpenDocumentTab,
  createOpenDocumentTab,
  markOpenDocumentTabSaved,
  updateOpenDocumentTab,
  upsertOpenDocumentTab,
} from './multiple-document-tabs.store';

/**
 * Covers the behavior where the app deduplicates document tabs and chooses the next tab after close.
 */
it('deduplicates document tabs and chooses the next tab after close', () => {
  const first = createOpenDocumentTab({
    storyId: 'story-main',
    documentId: 'chapter-1',
    title: 'Chapter 1',
    content: '',
  });
  const second = createOpenDocumentTab({
    storyId: 'story-main',
    documentId: 'chapter-2',
    title: 'Chapter 2',
    content: '',
  });

  const tabs = upsertOpenDocumentTab([first, second], {
    storyId: 'story-main',
    documentId: 'chapter-2',
    title: 'Chapter 2',
    content: '',
  });
  expect(tabs).toHaveLength(2);
  expect(adjacentOpenDocumentTabId(tabs, first.id, 1)).toBe(second.id);

  const closed = closeOpenDocumentTab(tabs, first.id);
  expect(closed.tabs).toHaveLength(1);
  expect(closed.nextActiveTabId).toBe(second.id);
});

/**
 * Covers the behavior where the app keeps the current active tab when closing a different tab.
 */
it('keeps the current active tab when closing a different tab', () => {
  const first = createOpenDocumentTab({
    storyId: 'story-main',
    documentId: 'chapter-1',
    title: 'Chapter 1',
    content: '',
  });
  const second = createOpenDocumentTab({
    storyId: 'story-main',
    documentId: 'chapter-2',
    title: 'Chapter 2',
    content: '',
  });
  const third = createOpenDocumentTab({
    storyId: 'story-main',
    documentId: 'chapter-3',
    title: 'Chapter 3',
    content: '',
  });

  const closed = closeOpenDocumentTabKeepingActive([first, second, third], first.id, third.id);

  expect(closed.tabs.map((tab) => tab.id)).toEqual([second.id, third.id]);
  expect(closed.nextActiveTabId).toBe(third.id);
});

/**
 * Covers the behavior where the app offers save, discard, and cancel choices for dirty tab close.
 */
it('offers save, discard, and cancel choices for dirty tab close', () => {
  const onCancel = vi.fn();
  const onDiscardAndClose = vi.fn();
  const onSaveAndClose = vi.fn();

  render(
    <DirtyDocumentCloseDialog
      title="Chapter 7"
      onCancel={onCancel}
      onDiscardAndClose={onDiscardAndClose}
      onSaveAndClose={onSaveAndClose}
    />,
  );

  expect(screen.getByRole('dialog', { name: 'Close document?' })).toHaveTextContent('Chapter 7');
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  fireEvent.click(screen.getByRole('button', { name: 'Discard changes' }));
  fireEvent.click(screen.getByRole('button', { name: 'Save and close' }));

  expect(onCancel).toHaveBeenCalledTimes(1);
  expect(onDiscardAndClose).toHaveBeenCalledTimes(1);
  expect(onSaveAndClose).toHaveBeenCalledTimes(1);
});

/**
 * Covers the behavior where the app uses the editor undo stack position instead of saved text equality for text dirty
 * state.
 */
it('uses the editor undo stack position instead of saved text equality for text dirty state', () => {
  const [clean] = [
    createOpenDocumentTab({
      storyId: 'story-main',
      documentId: 'chapter-1',
      title: 'Chapter 1',
      content: 'Saved text',
    }),
  ];

  const [edited] = updateOpenDocumentTab([clean], clean.id, {
    content: 'Changed text',
    historyUndoDepth: 1,
  });
  expect(edited.dirty).toBe(true);

  const [manuallyRetypedSavedText] = updateOpenDocumentTab([edited], clean.id, {
    content: 'Saved text',
    historyUndoDepth: 2,
  });
  expect(manuallyRetypedSavedText.dirty).toBe(true);

  const [undoneToSavePoint] = updateOpenDocumentTab([manuallyRetypedSavedText], clean.id, {
    content: 'Saved text',
    historyUndoDepth: 0,
  });
  expect(undoneToSavePoint.dirty).toBe(false);
});

/**
 * Covers the behavior where the app moves the undo-stack save point after a successful save.
 */
it('moves the undo-stack save point after a successful save', () => {
  const tab = createOpenDocumentTab({
    storyId: 'story-main',
    documentId: 'chapter-1',
    title: 'Chapter 1',
    content: 'Saved text',
  });
  const [edited] = updateOpenDocumentTab([tab], tab.id, {
    content: 'Changed text',
    historyUndoDepth: 3,
  });

  const [saved] = markOpenDocumentTabSaved([edited], {
    storyId: 'story-main',
    documentId: 'chapter-1',
    title: 'Chapter 1',
    content: 'Changed text',
  });

  expect(saved.dirty).toBe(false);
  expect(saved.savedUndoDepth).toBe(3);
  expect(saved.historyUndoDepth).toBe(3);

  const [undoneBeforeSavePoint] = updateOpenDocumentTab([saved], saved.id, {
    content: 'Saved text',
    historyUndoDepth: 2,
  });
  expect(undoneBeforeSavePoint.dirty).toBe(true);

  const [redoneToSavePoint] = updateOpenDocumentTab([undoneBeforeSavePoint], saved.id, {
    content: 'Changed text',
    historyUndoDepth: 3,
  });
  expect(redoneToSavePoint.dirty).toBe(false);
});
