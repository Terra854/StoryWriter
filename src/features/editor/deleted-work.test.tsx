/** Verify owner-scoped delete guards and the local restoration dialog without a desktop runtime. */
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { DeletedWorkDialog } from './deleted-work';
import { deletedSessionTab, deletionBlocked, survivingTabs } from './deleted-work.store';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const invoke = vi.mocked(invokeCommand);
const entry = {
  id: 'archive',
  kind: 'manuscript',
  title: 'Arrival',
  story_id: 'story-a',
  target_id: 'chapter-1',
  deleted_at: '2026-01-01T00:00:00Z',
};

afterEach(() => {
  cleanup();
  invoke.mockReset();
});

/** Story-wide guards include every open chapter but never match a same-ID chapter in another story. */
it('blocks only unsaved or saving owners and keeps drafts changed after approval', () => {
  const target = { storyId: 'story-a', documentId: 'chapter-1' };
  const saved = {
    ...target,
    kind: 'manuscript' as const,
    entryId: null,
    dirty: false,
    saving: false,
  };
  const other = { ...saved, storyId: 'story-b', dirty: true };
  const dirty = { ...saved, dirty: true };
  const world = {
    kind: 'worldEntry' as const,
    storyId: null,
    documentId: null,
    entryId: 'harbor',
    saving: true,
    dirty: false,
  };
  expect(deletionBlocked([saved, other, world], target)).toBe(false);
  expect(deletionBlocked([dirty], { storyId: 'story-a' })).toBe(true);
  expect(deletionBlocked([dirty], { ...target, documentId: 'chapter-2' })).toBe(false);
  expect(deletionBlocked([world], { entryId: 'harbor' })).toBe(true);
  expect(survivingTabs([dirty, other, world], target)).toEqual([dirty, other, world]);
  expect(survivingTabs([saved, other, world], target)).toEqual([other, world]);
  expect(deletedSessionTab({ id: 'story-a:chapter-1' }, target)).toBe(true);
  expect(deletedSessionTab({ id: 'story-b:chapter-1' }, target)).toBe(false);
  expect(
    deletedSessionTab({ id: 'world-entry:harbor', kind: 'world_entry' }, { entryId: 'harbor' }),
  ).toBe(true);
});

/** The retry must address the same archive without dropping the list or replacing the workspace on error. */
it('reports a collision, then refreshes the workspace only after successful restoration', async () => {
  const onRestored = vi.fn();
  const workspace = { root_path: 'book' };
  invoke
    .mockResolvedValueOnce([entry])
    .mockRejectedValueOnce('Destination occupied')
    .mockResolvedValueOnce(workspace);
  render(<DeletedWorkDialog projectPath="book" onRestored={onRestored} onClose={vi.fn()} />);
  const button = await screen.findByRole('button', { name: /Restore Arrival/ });
  expect(invoke).toHaveBeenCalledWith('list_deleted_work', { projectPath: 'book' });
  fireEvent.click(button);
  expect((await screen.findByRole('alert')).textContent).toContain('Destination occupied');
  expect(onRestored).not.toHaveBeenCalled();
  await act(async () => fireEvent.click(button));
  expect(invoke).toHaveBeenLastCalledWith('restore_deleted_work', {
    projectPath: 'book',
    itemId: 'archive',
  });
  expect(onRestored).toHaveBeenCalledWith(workspace);
});

/** Late native completions cannot activate an old project's workspace after its dialog closed. */
it('ignores results after switching projects', async () => {
  let finish!: (value: unknown) => void;
  invoke.mockResolvedValueOnce([entry]).mockImplementationOnce(
    () =>
      new Promise((resolve) => {
        finish = resolve;
      }),
  );
  const onRestored = vi.fn();
  const view = render(
    <DeletedWorkDialog projectPath="book" onRestored={onRestored} onClose={vi.fn()} />,
  );
  fireEvent.click(await screen.findByRole('button', { name: /Restore Arrival/ }));
  view.unmount();
  await act(async () => finish({ root_path: 'book' }));
  expect(onRestored).not.toHaveBeenCalled();
});

/** An empty archive is a valid result and never dispatches a restore on Escape. */
it('shows an empty list and supports keyboard dismissal', async () => {
  invoke.mockResolvedValueOnce([]);
  const onClose = vi.fn();
  render(<DeletedWorkDialog projectPath="book" onRestored={vi.fn()} onClose={onClose} />);
  await screen.findByText(/No deleted work/);
  fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
  expect(onClose).toHaveBeenCalledOnce();
  expect(invoke).toHaveBeenCalledOnce();
});
