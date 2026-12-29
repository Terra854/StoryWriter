/** Keep the desktop identity, write scope and citation payload aligned with native commands. */
import { expect, it, vi } from 'vitest';
import { setContextEntryPin } from '../context/pin-context-entries.api';
import { readWorldTab, saveWorldNotes } from './edit-world-entries.api';

const invokeCommand = vi.hoisted(() => vi.fn());
vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand }));

/** Only an explicit confirmation sends local drafts to native evidence verification. */
it('reads the owner alone on open and binds the review to the exact entry version', async () => {
  const request = { project_path: '/project', entry_id: 'entry' };
  const owner = { expected_project_id: 'uuid', expected_root: '/resolved' };
  await readWorldTab('/project', 'entry', 'uuid', '/resolved');
  expect(invokeCommand).toHaveBeenLastCalledWith('read_world_tab', { request, guard: owner });
  await readWorldTab('/project', 'entry', 'uuid', '/resolved', {
    diskVersion: 'v2',
    loadedDocuments: [
      {
        storyId: 'story',
        documentId: 'chapter',
        title: 'One',
        content: '',
        targetType: 'manuscript',
      },
    ],
  });
  expect(invokeCommand).toHaveBeenLastCalledWith('read_world_tab', {
    request,
    guard: { ...owner, expected_disk_version: 'v2' },
    loadedDocuments: [
      {
        story_id: 'story',
        document_id: 'chapter',
        title: 'One',
        content: '',
        target_type: 'manuscript',
      },
    ],
  });
});

/** Notes and pin requests may never echo a stale copy of unrelated metadata or facts. */
it('submits only the intended world edits under the same owner guard', async () => {
  const identity = { projectId: 'uuid', resolvedRoot: '/resolved', diskVersion: 'v1' };
  const request = { project_path: '/project', entry_id: 'entry' };
  const guard = {
    expected_project_id: 'uuid',
    expected_root: '/resolved',
    expected_disk_version: 'v1',
  };
  await saveWorldNotes('/project', {
    ...identity,
    entryId: 'entry',
    name: 'Name',
    notes: 'A\r\nB',
  });
  expect(invokeCommand).toHaveBeenLastCalledWith('save_world_notes', {
    request: { ...request, name: 'Name', notes: 'A\r\nB' },
    guard: { ...guard, revision_source: null, revision_summary: null },
  });
  await setContextEntryPin('/project', 'entry', true, identity);
  expect(invokeCommand).toHaveBeenLastCalledWith('set_context_entry_pin', {
    request: { ...request, pinned: true },
    guard,
  });
});
