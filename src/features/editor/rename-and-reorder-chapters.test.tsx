/**
 * Tests Rename and reorder chapters behavior for the editor feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Rename And Reorder Chapters.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { RenameChapterView } from './rename-and-reorder-chapters';
import { reorderDocumentIds } from './rename-and-reorder-chapters.store';
import {
  createOpenDocumentTab,
  renameOpenDocumentTabPersisted,
} from './multiple-document-tabs.store';

/**
 * Stores the documents value used by the Rename and reorder chapters workflow.
 */
const documents = [
  {
    id: 'chapter-1',
    story_id: 'story-main',
    title: 'One',
    kind: 'chapter',
    status: 'draft',
    content_path: '',
    metadata_path: '',
    display_order: 1,
    word_count: 0,
    scene_count: 0,
    created_at: '',
    updated_at: '',
    last_saved_at: null,
  },
  {
    id: 'chapter-2',
    story_id: 'story-main',
    title: 'Two',
    kind: 'chapter',
    status: 'draft',
    content_path: '',
    metadata_path: '',
    display_order: 2,
    word_count: 0,
    scene_count: 0,
    created_at: '',
    updated_at: '',
    last_saved_at: null,
  },
  {
    id: 'chapter-3',
    story_id: 'story-main',
    title: 'Three',
    kind: 'chapter',
    status: 'draft',
    content_path: '',
    metadata_path: '',
    display_order: 3,
    word_count: 0,
    scene_count: 0,
    created_at: '',
    updated_at: '',
    last_saved_at: null,
  },
];

/**
 * Covers the behavior where the app collects a renamed chapter title before saving.
 */
it('collects a renamed chapter title before saving', () => {
  const onRename = vi.fn();

  render(<RenameChapterView document={documents[1]} onRename={onRename} />);

  fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Middle Turn' } });
  fireEvent.click(screen.getByRole('button', { name: 'Rename chapter' }));

  expect(onRename).toHaveBeenCalledWith({
    storyId: 'story-main',
    documentId: 'chapter-2',
    title: 'Middle Turn',
  });
});

/**
 * Covers the behavior where the app moves a chapter by returning a complete ordered document id list.
 */
it('moves a chapter by returning a complete ordered document id list', () => {
  expect(reorderDocumentIds(documents, 'chapter-2', -1)).toEqual({
    storyId: 'story-main',
    orderedDocumentIds: ['chapter-2', 'chapter-1', 'chapter-3'],
  });
  expect(reorderDocumentIds(documents, 'chapter-3', 1)).toBeNull();
});

/**
 * Covers the behavior where the app persisted rename updates saved title without dirtying unchanged content.
 */
it('persisted rename updates saved title without dirtying unchanged content', () => {
  const tab = createOpenDocumentTab({
    storyId: 'story-main',
    documentId: 'chapter-1',
    title: 'One',
    content: 'Text',
  });

  const [renamed] = renameOpenDocumentTabPersisted([tab], 'story-main:chapter-1', 'Opening');

  expect(renamed.title).toBe('Opening');
  expect(renamed.savedTitle).toBe('Opening');
  expect(renamed.dirty).toBe(false);
});
