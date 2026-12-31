/** Exercise private planning forms, their local close decision and the shared native leave guard. */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { DraftSession, DraftSessionContext } from '../workspace/private-drafts';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { PlanningWorkspace } from './index';
import { newTrack } from './studio/model';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const ipc = vi.mocked(invokeCommand);
const story = { project_id: 'project', kind: 'novel', status: 'draft', logline: '', timeline_anchor: null };
const workspace: ProjectWorkspace = {
  root_path: 'root',
  resolved_root: 'physical',
  project_id: 'project',
  project_name: 'Novel',
  stories: [
    { ...story, id: 's', name: 'First', display_order: 0 },
    { ...story, id: 't', name: 'Second', display_order: 1 },
  ],
  documents: [],
  active_story_id: 's',
  active_document_id: null,
};
const track = { ...newTrack('s', 'thread'), title: 'Mystery' };
const data = { overviews: [], series: [], tracks: [track] };

beforeEach(() => {
  ipc.mockReset().mockImplementation(async (command) => {
    if (command === 'read_planning') return { version: '1', data };
    if (command === 'read_storyboard') return { cards: [], omissions: [], chapters: [] };
    if (command === 'read_editorial')
      return { version: '1', items: [], passes: [], planned_revisions: [] };
    throw Error('Cannot save this revision');
  });
});

/** Start from a clean manuscript. Only an unsubmitted planning form should prevent a quit. */
async function open() {
  const session = new DraftSession();
  const onClose = vi.fn();
  render(
    <DraftSessionContext value={session}>
      <PlanningWorkspace
        workspace={workspace}
        tabs={[]}
        onClose={onClose}
        onOpen={vi.fn()}
        onOpenEntry={vi.fn()}
        onJump={vi.fn()}
        onPublish={vi.fn()}
      />
    </DraftSessionContext>,
  );
  await waitFor(() => expect(screen.getByText('New thread')).toBeEnabled());
  return { session, onClose };
}

it('keeps a new track through a cancelled story switch and a failed in-flight save', async () => {
  const { session, onClose } = await open();
  fireEvent.click(screen.getByText('New thread'));
  fireEvent.change(screen.getByLabelText('Thread title'), { target: { value: 'Unpublished' } });
  expect(session.labels()).toEqual(['Narrative planning']);
  fireEvent.change(screen.getByLabelText('Planning story'), { target: { value: 't' } });
  fireEvent.click(screen.getByText('Keep editing'));
  expect(screen.getByLabelText('Planning story')).toHaveValue('s');
  let fail!: (reason: Error) => void;
  ipc.mockImplementationOnce(
    () =>
      new Promise((_, reject) => {
        fail = reject;
      }),
  );
  fireEvent.click(screen.getByText('Save thread'));
  expect(session.saving).toBe(true);
  expect(screen.getByLabelText('Close planning')).toBeDisabled();
  await act(async () => {
    fail(Error('Save failed'));
  });
  expect(session.saving).toBe(false);
  expect(screen.getByLabelText('Thread title')).toHaveValue('Unpublished');
  expect(session.labels()).toEqual(['Narrative planning']);
  fireEvent.click(screen.getByLabelText('Close planning'));
  fireEvent.click(screen.getByText('Discard changes'));
  expect(onClose).toHaveBeenCalledOnce();
  expect(session.labels()).toEqual([]);
});

it('guards a nested task on Escape and keeps its typed text after a failed save', async () => {
  const { session, onClose } = await open();
  fireEvent.click(screen.getByText('Mystery'));
  fireEvent.click(screen.getByText('Create revision task'));
  await waitFor(() => expect(screen.getByLabelText('Task title')).toBeEnabled());
  fireEvent.change(screen.getByLabelText('Task title'), { target: { value: 'Protect this task' } });
  expect(session.labels()).toEqual(['Planning task']);
  fireEvent(
    screen.getByLabelText('Close planning').closest('dialog')!,
    new window.Event('cancel', { cancelable: true }),
  );
  fireEvent.click(screen.getByText('Keep editing'));
  fireEvent.click(screen.getByText('Save revision task'));
  await screen.findByText(/Could not save this change/);
  expect(screen.getByLabelText('Task title')).toHaveValue('Protect this task');
  expect(onClose).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Cancel task'));
  fireEvent.click(screen.getByText('Discard changes'));
  expect(session.labels()).toEqual([]);
  expect(screen.queryByLabelText('Task title')).toBeNull();
});
