/** Exercise the durable IPC payload and the review-only behavior after reopening a project. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { createOpenDocumentTab } from './multiple-document-tabs.store';
import { beginSaveBatch, type SaveReceipt } from './save-batch';
import { SaveBatchRecovery } from './save-batch-recovery';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const ipc = vi.mocked(invokeCommand);
const workspace = {
  project_id: 'P',
  project_name: 'Novel',
  root_path: '/alias',
  resolved_root: '/physical',
  stories: [],
  documents: [],
  active_story_id: null,
  active_document_id: null,
};
const chapter = createOpenDocumentTab({
  storyId: 's',
  documentId: 'c',
  title: 'Chapter',
  content: 'private manuscript',
  diskVersion: 'v1',
});
const entry = createOpenDocumentTab({
  kind: 'worldEntry',
  entryId: 'e',
  title: 'Port',
  content: 'private notes',
  diskVersion: 'old',
});
beforeEach(() => {
  ipc.mockReset().mockResolvedValue([]);
});

it('persists ordered identities before writing, without copying text or native errors', async () => {
  const requests: unknown[] = [];
  ipc.mockImplementation(async (_name, args) => {
    requests.push(window.structuredClone(args?.request));
    return [];
  });
  const batch = await beginSaveBatch(workspace, [chapter, entry], (id) => 'session-' + id);
  const saved = { id: chapter.id, status: 'saved' as const };
  const failed = { id: entry.id, status: 'conflicted' as const, reason: 'private native error' };
  await batch.record(saved, 'v2');
  await batch.record(failed);
  await batch.finish([saved, failed]);
  expect(requests[0]).toMatchObject({
    action: 'begin',
    projectPath: '/alias',
    projectId: 'P',
    resolvedRoot: '/physical',
    batch: {
      revision: 0,
      targets: [
        {
          id: chapter.id,
          generation: 0,
          session: 'session-s:c',
          status: 'pending',
          expectedVersion: 'v1',
        },
        { id: entry.id, status: 'pending' },
      ],
    },
  });
  expect(requests[requests.length - 1]).toMatchObject({
    action: 'update',
    batch: {
      revision: 3,
      targets: [
        { status: 'saved', committedVersion: 'v2' },
        { status: 'conflicted', warning: true },
      ],
    },
  });
  expect(JSON.stringify(requests)).not.toContain('private');
});

it('dismisses a clean batch only at its acknowledged revision', async () => {
  const batch = await beginSaveBatch(workspace, [chapter], () => 'one');
  const row = { id: chapter.id, status: 'saved' as const };
  await batch.record(row, 'v2');
  await batch.finish([row]);
  expect(ipc).toHaveBeenLastCalledWith('save_batch', {
    request: expect.objectContaining({ action: 'dismiss', revision: 1 }),
  });
});

it('lists missing tabs and changed versions without resaving, and retains notices on failed dismissal', async () => {
  await beginSaveBatch(workspace, [chapter, entry], () => 'id');
  const batch = (ipc.mock.calls[0][1]?.request as { batch: SaveReceipt }).batch;
  ipc
    .mockReset()
    .mockResolvedValueOnce({ records: [batch], damaged: 0 })
    .mockRejectedValueOnce(new Error('newer receipt'))
    .mockResolvedValue([]);
  const openWorld = vi.fn();
  render(
    <SaveBatchRecovery
      workspace={workspace}
      tabs={[{ ...chapter, diskVersion: 'external' }]}
      openWorld={openWorld}
      openDocument={vi.fn()}
    />,
  );
  expect(await screen.findByText(/unconfirmed · verify disk changes/)).toBeVisible();
  fireEvent.click(screen.getByText('Open Port'));
  expect(openWorld).toHaveBeenCalledWith('e');
  expect(ipc).toHaveBeenCalledTimes(1);
  fireEvent.click(screen.getByText(/Mark reviewed/));
  expect(await screen.findByRole('alert')).toHaveTextContent('newer receipt');
  fireEvent.click(screen.getByText(/Mark reviewed/));
  await waitFor(() => expect(screen.queryByText('Open Port')).toBeNull());
  expect(ipc.mock.calls.every(([name]) => name === 'save_batch')).toBe(true);
});
