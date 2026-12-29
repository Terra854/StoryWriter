/** Chapter acknowledgements must never adopt unrelated or newer editor buffers. */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { renameChapter, reorderChapters } from './rename-and-reorder-chapters.api';
import { describe, expect, it, vi } from 'vitest';
import {
  applyChapterVersionChanges,
  createOpenDocumentTab,
  updateOpenDocumentTab,
} from './multiple-document-tabs.store';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));

describe('verified chapter metadata changes', () => {
  it('advances only qualified baselines and preserves unsaved typing across an inactive rename', () => {
    const first = createOpenDocumentTab({
      storyId: 'a',
      documentId: 'one',
      title: 'Original',
      content: 'base',
      diskVersion: 'a0',
    });
    const second = createOpenDocumentTab({
      storyId: 'b',
      documentId: 'one',
      title: 'Other',
      content: 'other',
      diskVersion: 'b0',
    });
    const submitted = updateOpenDocumentTab([first, second], first.id, { content: 'unsaved' });
    const current = updateOpenDocumentTab(submitted, first.id, { content: 'new typing' });
    const changes = [{ story_id: 'a', document_id: 'one', previous: 'a0', disk_version: 'a1' }];
    const next = applyChapterVersionChanges(current, submitted, changes, {
      id: first.id,
      title: 'New',
    });
    expect(next[0]).toMatchObject({
      content: 'new typing',
      savedContent: 'base',
      title: 'New',
      savedTitle: 'New',
      diskVersion: 'a1',
      dirty: true,
    });
    expect(next[1]).toBe(second);
    const reordered = applyChapterVersionChanges(next, next, [
      { ...changes[0], previous: 'a1', disk_version: 'a2' },
    ]);
    expect(reordered[0]).toMatchObject({ diskVersion: 'a2', content: 'new typing', dirty: true });
    expect(applyChapterVersionChanges(reordered, submitted, changes)[0]).toBe(reordered[0]);
  });
  it('preserves a newer dirty title when an earlier rename finishes', () => {
    const before = [
      createOpenDocumentTab({
        storyId: 'a',
        documentId: 'one',
        title: 'Original',
        content: 'base',
        diskVersion: 'old',
      }),
    ];
    const current = updateOpenDocumentTab(before, before[0].id, { title: 'Newer' });
    const [result] = applyChapterVersionChanges(
      current,
      before,
      [{ story_id: 'a', document_id: 'one', previous: 'old', disk_version: 'new' }],
      { id: before[0].id, title: 'Earlier' },
    );
    expect(result).toMatchObject({
      title: 'Newer',
      savedTitle: 'Earlier',
      dirty: true,
      diskVersion: 'new',
    });
  });
});
describe('structural command baselines', () => {
  it('checks the saved version of an inactive dirty tab and the reviewed tree row of a closed chapter', async () => {
    const tab = createOpenDocumentTab({
      storyId: 'a',
      documentId: 'one',
      title: 'One',
      content: 'base',
      diskVersion: 'saved',
    });
    const dirty = updateOpenDocumentTab([tab], tab.id, { content: 'unsaved' });
    const rows = [
      { id: 'one', story_id: 'a' },
      { id: 'two', story_id: 'a' },
    ];
    const workspace = {
      documents: rows,
      project_id: 'original',
      resolved_root: 'canonical',
    } as ProjectWorkspace;
    const invoke = vi.mocked(invokeCommand);
    invoke.mockReset();
    invoke
      .mockResolvedValueOnce('closed')
      .mockResolvedValueOnce({ documents: rows, workspace, versions: [] });
    await reorderChapters(
      'root',
      { storyId: 'a', orderedDocumentIds: ['two', 'one'] },
      workspace,
      dirty,
    );
    expect(invoke).toHaveBeenCalledTimes(2);
    expect(invoke).toHaveBeenNthCalledWith(1, 'chapter_review_version', {
      path: 'root',
      projectId: 'original',
      resolvedRoot: 'canonical',
      storyId: 'a',
      documentId: 'two',
    });
    expect(invoke).toHaveBeenLastCalledWith(
      'reorder_chapters',
      expect.objectContaining({
        projectId: 'original',
        resolvedRoot: 'canonical',
        guards: [
          { story_id: 'a', document_id: 'two', disk_version: 'closed', reviewed: rows[1] },
          { story_id: 'a', document_id: 'one', disk_version: 'saved', reviewed: null },
        ],
      }),
    );
  });

  it('does not replace a missing open baseline with a fresh read', async () => {
    const tab = createOpenDocumentTab({
      storyId: 'a',
      documentId: 'one',
      title: 'One',
      content: 'base',
    });
    const workspace = { documents: [{ id: 'one', story_id: 'a' }] } as ProjectWorkspace;
    const invoke = vi.mocked(invokeCommand);
    invoke.mockReset();
    await expect(
      renameChapter('root', { storyId: 'a', documentId: 'one', title: 'New' }, workspace, [tab]),
    ).rejects.toThrow('Reopen');
    expect(invoke).not.toHaveBeenCalled();
  });
});
