/** Exercise reviewed identity changes against the same guarded IPC as the notes editor. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { DraftSession, DraftSessionContext } from '../workspace/private-drafts';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { WorldMetadataDialog } from './world-metadata';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const category = {
  id: 'crew',
  name: 'Crew',
  project_id: 'project',
  icon_key: 'user',
  plural_name: 'Crews',
  accent_color: '#abcdef',
  display_order: 1,
  default_open: true,
};
const second = { ...category, id: 'port', name: 'Port', plural_name: 'Ports' };
const entry = {
  id: 'entry',
  name: 'Anya',
  project_id: 'project',
  category_id: 'crew',
  aliases: ['Captain, East\nGate'],
  summary: '',
  status: 'draft',
  notes_path: 'world/entries/entry.md',
  pinned: true,
};
const workspace: ProjectWorkspace = {
  project_id: 'project',
  root_path: 'local',
  resolved_root: 'resolved',
  project_name: 'Archive',
  active_story_id: null,
  active_document_id: null,
  stories: [],
  documents: [],
  world_entries: [entry],
  world_categories: [category, second],
};
const base = { entry, disk_version: 'original', notes: 'Private notes', fact_count: 1 };
const review = {
  state: 'review',
  token: 'reviewed',
  collisions: [{ entry_id: 'other', label: 'Ana', name: 'Ana Grey' }],
};
const receipt = {
  state: 'saved',
  record: {
    workspace,
    entry: { ...entry, name: 'Ana' },
    disk_version: 'next',
    notes: base.notes,
    facts: [],
  },
};
const invoke = vi.mocked(invokeCommand);
beforeEach(() => {
  invoke.mockReset().mockResolvedValueOnce(base);
});

/** Render a separate unsaved-work session so that leave guards can be asserted directly. */
function open(blocked = false, tabVersion = 'original', owner = workspace) {
  const session = new DraftSession();
  const onClose = vi.fn();
  const onSaved = vi.fn();
  const ui = render(
    <DraftSessionContext.Provider value={session}>
      <WorldMetadataDialog
        workspace={owner}
        entryId="entry"
        tabVersion={tabVersion}
        blocked={blocked}
        onClose={onClose}
        onSaved={onSaved}
      />
    </DraftSessionContext.Provider>,
  );
  return { onSaved, onClose, session, ...ui };
}

it('reviews shared names and preserves an old name and a multiline alias without submitting companions', async () => {
  invoke.mockResolvedValueOnce(review).mockResolvedValueOnce(receipt);
  const { session, onSaved, onClose, unmount } = open();
  const name = await screen.findByLabelText('Entry name');
  expect(invoke).toHaveBeenCalledWith('read_world_tab', {
    request: { project_path: 'local', entry_id: 'entry' },
    guard: expect.objectContaining({ expected_project_id: 'project', expected_root: 'resolved' }),
  });
  fireEvent.change(name, { target: { value: 'Ana' } });
  fireEvent.click(screen.getByLabelText('Keep “Anya” as an alias'));
  fireEvent.change(screen.getByLabelText('Category'), { target: { value: 'port' } });
  fireEvent.change(screen.getByLabelText('Entry status'), { target: { value: 'canon' } });
  fireEvent.change(screen.getByLabelText('Summary'), { target: { value: 'Private summary' } });
  expect(session.labels()).toEqual(['World entry details']);
  fireEvent.click(screen.getByText('Save details'));
  expect(await screen.findByRole('alert')).toHaveTextContent('Ana Grey (other)');
  expect(onSaved).not.toHaveBeenCalled();
  expect(onClose).not.toHaveBeenCalled();
  const request = {
    project_path: 'local',
    project_id: 'project',
    resolved_root: 'resolved',
    entry_id: 'entry',
    expected_disk_version: 'original',
    category: second,
    name: 'Ana',
    status: 'canon',
    summary: 'Private summary',
    aliases: [entry.aliases[0], 'Anya'],
    collision_review: null,
  };
  expect(invoke).toHaveBeenLastCalledWith('save_world_metadata', { request });
  fireEvent.click(screen.getByText('Save with shared labels'));
  await waitFor(() => expect(onSaved).toHaveBeenCalledWith(receipt.record, 'original'));
  expect(invoke).toHaveBeenLastCalledWith('save_world_metadata', {
    request: { ...request, collision_review: 'reviewed' },
  });
  expect(onClose).toHaveBeenCalledTimes(1);
  expect(session.saving).toBe(false);
  unmount();
  expect(session.labels()).toEqual([]);
});

it('drops a prior confirmation after editing, keeps a rejected draft and requires explicit discard', async () => {
  invoke.mockResolvedValueOnce(review).mockRejectedValueOnce('save_conflict: changed on disk');
  const { session, onSaved, onClose } = open();
  fireEvent.change(await screen.findByLabelText('Entry name'), { target: { value: 'Ana' } });
  fireEvent.click(screen.getByText('Save details'));
  await screen.findByText('Save with shared labels');
  fireEvent.click(screen.getByText('Add alias'));
  fireEvent.change(screen.getByLabelText('Alias 2'), { target: { value: 'Skipper' } });
  expect(screen.queryByText('Save with shared labels')).toBeNull();
  fireEvent.click(screen.getByText('Save details'));
  expect(await screen.findByRole('alert')).toHaveTextContent('changed on disk');
  expect(invoke).toHaveBeenLastCalledWith('save_world_metadata', {
    request: expect.objectContaining({
      aliases: [entry.aliases[0], 'Skipper'],
      collision_review: null,
    }),
  });
  expect(session.saving).toBe(false);
  fireEvent.click(screen.getByText('Cancel'));
  expect(onClose).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Keep editing'));
  expect(screen.getByLabelText('Alias 2')).toHaveValue('Skipper');
  fireEvent.click(screen.getByLabelText('Remove alias 1'));
  expect(screen.getByLabelText('Alias 1')).toHaveValue('Skipper');
  fireEvent.click(screen.getByText('Cancel'));
  fireEvent.click(screen.getByText('Discard changes'));
  expect(onClose).toHaveBeenCalledOnce();
  expect(onSaved).not.toHaveBeenCalled();
});

it.each([
  [true, 'original'],
  [false, 'changed'],
] as const)('protects dirty and outdated notes tabs (%s, %s)', async (blocked, version) => {
  open(blocked, version);
  expect(await screen.findByLabelText('Entry name')).toBeDisabled();
  expect(screen.getByText('Save details')).toBeDisabled();
  expect(invoke).toHaveBeenCalledOnce();
});

it('requires an explicit replacement for an orphaned or ambiguous category and blocks close during publication', async () => {
  const { session, onClose } = open(false, 'original', {
    ...workspace,
    world_categories: [category, category, second],
  });
  let release!: (value: typeof receipt) => void;
  invoke.mockReturnValueOnce(
    new Promise<typeof receipt>((resolve) => {
      release = resolve;
    }),
  );
  await screen.findByText('Select an available category');
  expect(screen.getByText('Save details')).toBeDisabled();
  fireEvent.change(screen.getByLabelText('Category'), { target: { value: 'port' } });
  fireEvent.click(screen.getByText('Save details'));
  expect(session.saving).toBe(true);
  expect(screen.getByText('Cancel')).toBeDisabled();
  release(receipt);
  await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
  expect(session.saving).toBe(false);
});

it('refuses to publish a response from a different project copy', async () => {
  invoke.mockResolvedValueOnce({
    ...receipt,
    record: { ...receipt.record, workspace: { ...workspace, resolved_root: 'copy' } },
  });
  const { onSaved, onClose } = open();
  fireEvent.change(await screen.findByLabelText('Entry name'), { target: { value: 'Ana' } });
  fireEvent.click(screen.getByText('Save details'));
  expect(await screen.findByRole('alert')).toHaveTextContent('could not be verified');
  expect(onSaved).not.toHaveBeenCalled();
  expect(onClose).not.toHaveBeenCalled();
});
