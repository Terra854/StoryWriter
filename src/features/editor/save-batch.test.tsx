/** Exercise the durable IPC payload and the review-only behavior after reopening a project. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { createOpenDocumentTab } from './multiple-document-tabs.store';
import { beginSaveBatch, canRetryBatchTarget, type SaveReceipt } from './save-batch';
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

it('shows a lost acknowledgement beside an outstanding world entry without saving either', async () => {
  await beginSaveBatch(workspace, [chapter, entry], () => 'session');
  const batch = (ipc.mock.calls[0][1]?.request as { batch: SaveReceipt }).batch;
  for (const target of batch.targets) target.submission = { text: 'text', draft: 'draft' };
  const world = { ...entry, dirty: true };
  const retry = vi.fn();
  const pending = {
    id: world.id,
    liveMatches: true,
    diskTextMatches: false,
    protected: world,
    disk: { ...world, content: 'unchanged saved notes' },
  };
  ipc
    .mockReset()
    .mockResolvedValueOnce({ records: [batch], damaged: 1 })
    .mockResolvedValueOnce({
      comparisons: [
        {
          id: chapter.id,
          protected: null,
          diskTextMatches: true,
          liveMatches: false,
          disk: { ...chapter, diskVersion: 'new' },
        },
        pending,
      ],
    });
  const props = { workspace, openWorld: vi.fn(), openDocument: vi.fn(), retry };
  const { rerender } = render(<SaveBatchRecovery {...props} tabs={[world]} />);
  expect(await screen.findByRole('alert')).toHaveTextContent('unreadable');
  fireEvent.click(screen.getByText('Compare saved drafts'));
  expect(await screen.findByText(/Submitted title and text match disk/)).toHaveTextContent(
    'Write unconfirmed',
  );
  expect(screen.getByText(/Submitted changes outstanding/)).toBeVisible();
  expect(screen.queryByText('Retry Chapter')).toBeNull();
  expect(screen.getByText('Retry Port')).toBeVisible();
  expect(retry).not.toHaveBeenCalled();
  // Replacing an open tab, even with an identical ID, invalidates the previous comparison.
  rerender(<SaveBatchRecovery {...props} tabs={[{ ...world, content: 'new typing' }]} />);
  expect(screen.queryByText('Retry Port')).toBeNull();
  expect(screen.getByText('Open draft changed. Compare again.')).toBeVisible();
  const target = batch.targets[1];
  expect(canRetryBatchTarget(target, pending, world)).toBe(true);
  expect(canRetryBatchTarget({ ...target, submission: undefined }, pending, world)).toBe(false);
  expect(canRetryBatchTarget({ ...target, status: 'saved' }, pending, world)).toBe(false);
  expect(canRetryBatchTarget({ ...target, status: 'conflicted' }, pending, world)).toBe(false);
  expect(canRetryBatchTarget(target, { ...pending, disk: null }, world)).toBe(false);
  expect(canRetryBatchTarget(target, { ...pending, liveMatches: false }, world)).toBe(false);
  expect(canRetryBatchTarget(target, { ...pending, diskTextMatches: true }, world)).toBe(false);
});

it('carries native fingerprints forward without persisting the draft body', async () => {
  const submission = { text: 'text fingerprint', draft: 'identity fingerprint' };
  ipc.mockImplementationOnce(async (_name, args) => {
    const { batch } = args?.request as { batch: SaveReceipt };
    return { records: [{ ...batch, targets: [{ ...batch.targets[0], submission }] }] };
  });
  const batch = await beginSaveBatch(workspace, [chapter], () => 'session');
  await batch.record({ id: chapter.id, status: 'saved' }, 'new');
  expect(ipc.mock.calls[1][1]?.request).toMatchObject({ batch: { targets: [{ submission }] } });
  expect(JSON.stringify(ipc.mock.calls)).not.toContain('private manuscript');
});
