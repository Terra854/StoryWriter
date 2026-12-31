/** Verify that navigating or completing an older write cannot replace private fact work. */
import { fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { DraftSession, DraftSessionContext } from '../workspace/private-drafts';
import { WorldFactReview } from './world-fact-review';
import { factDraftIdentity, requireFinishedFactDrafts } from './fact-drafts';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const invoke = vi.mocked(invokeCommand);
const owner = { project_id: 'book', resolved_root: 'opened-root' };
const guard = { expected_project_id: 'book', expected_root: 'opened-root' };
const source = {
  source: { project_id: 'book', kind: 'manuscript' as const, story_id: 's', document_id: 'ch' },
  title: 'Prologue',
  story_name: 'Coast',
  field: 'body',
  version: 'opening',
  quote: 'fog',
  before: '',
  after: '',
  start: 0,
  end: 3,
};

/** Two owners deliberately share the same fact ID and version. */
function record(id = 'port', version = 'base') {
  return {
    entry: { id, project_id: 'book', name: id },
    workspace: { ...owner, world_entries: [] },
    facts: [
      { id: 'weather', predicate: 'Weather', value: 'Fog', status: 'accepted', source: 'Log' },
    ],
    disk_version: version,
    notes: '',
  };
}

/** Simulate the same project-scoped provider used across panel and tab changes. */
function panel(session: DraftSession, id = 'port', quote = source) {
  return (
    <DraftSessionContext.Provider value={session}>
      <WorldFactReview
        owner={owner}
        projectPath="folder"
        entryId={id}
        sourceAnchor={quote}
        dirty={false}
        onSaved={vi.fn()}
        onOpenSource={vi.fn()}
      />
    </DraftSessionContext.Provider>
  );
}

beforeEach(() => invoke.mockReset());

it('retains a quotation and optional positions by owner and submits the original reviewed source', async () => {
  const session = new DraftSession();
  invoke
    .mockResolvedValueOnce(record())
    .mockResolvedValueOnce(record('sea'))
    .mockResolvedValueOnce(record())
    .mockResolvedValueOnce(record('port', 'changed'));
  const view = render(panel(session));
  const predicate = await screen.findByLabelText('Fact predicate');
  expect(invoke).toHaveBeenCalledWith('read_world_entry', expect.objectContaining({ guard }));
  predicate.focus();
  fireEvent.change(predicate, { target: { value: 'Tide' } });
  expect(predicate).toHaveFocus();
  fireEvent.change(screen.getByLabelText('Fact value'), { target: { value: 'High' } });
  fireEvent.change(screen.getByLabelText('Valid from year'), { target: { value: '0' } });
  fireEvent.change(screen.getByLabelText('Valid from order'), { target: { value: '7' } });
  fireEvent.click(screen.getByLabelText(/Attach source/));
  expect(session.labels()).toEqual(['World fact proposal']);
  expect(() =>
    requireFinishedFactDrafts(session, factDraftIdentity('folder', owner, 'port')),
  ).toThrow(/unfinished/);
  expect(() =>
    requireFinishedFactDrafts(session, factDraftIdentity('folder', owner, 'sea')),
  ).not.toThrow();
  view.rerender(panel(session, 'sea'));
  expect(await screen.findByLabelText('Fact predicate')).toHaveValue('');
  view.rerender(panel(session, 'port', { ...source, quote: 'ice', title: 'Other' }));
  const restored = await screen.findByLabelText('Fact predicate');
  expect(restored).toHaveValue('Tide');
  expect(screen.getByLabelText(/Attach source quotation · fog/)).toBeChecked();
  fireEvent.submit(restored.closest('form')!);
  await screen.findByText('Proposed for review.');
  expect(invoke).toHaveBeenLastCalledWith(
    'review_world_fact',
    expect.objectContaining({
      guard,
      request: expect.objectContaining({
        source: 'Prologue',
        provenance: source,
        valid_from: 0,
        valid_from_order: 7,
      }),
    }),
  );
  expect(session.labels()).toEqual([]);
  expect(restored).toHaveValue('');
  expect(screen.getByLabelText('Valid from order')).toHaveValue(null);
});

it('keeps newer typing during a pending proposal, and discards deliberately', async () => {
  const session = new DraftSession();
  let finish!: (value: unknown) => void;
  invoke.mockResolvedValueOnce(record()).mockReturnValueOnce(
    new Promise((resolve) => {
      finish = resolve;
    }),
  );
  render(panel(session));
  const field = await screen.findByLabelText('Fact predicate');
  fireEvent.change(field, { target: { value: 'Old' } });
  fireEvent.change(screen.getByLabelText('Fact value'), { target: { value: 'High' } });
  fireEvent.submit(field.closest('form')!);
  expect(session.saving).toBe(true);
  fireEvent.change(field, { target: { value: 'New' } });
  finish(record('port', 'changed'));
  await waitFor(() => expect(session.saving).toBe(false));
  expect(field).toHaveValue('New');
  expect(session.labels()).toHaveLength(1);
  fireEvent.click(screen.getByRole('button', { name: 'Discard proposal draft' }));
  expect(field).toHaveValue('');
  expect(session.labels()).toEqual([]);
});

it('resumes timing and connection edits only against the same reviewed version', async () => {
  const session = new DraftSession();
  invoke
    .mockResolvedValueOnce(record())
    .mockResolvedValueOnce(record())
    .mockResolvedValueOnce(record())
    .mockResolvedValueOnce(record('port', 'next'));
  const view = render(panel(session));
  fireEvent.click(await screen.findByText('Edit timing'));
  const timing = () => within(screen.getByRole('form', { name: 'Edit fact timing' }));
  fireEvent.change(timing().getByLabelText('Valid from year'), { target: { value: '7' } });
  view.rerender(<div />);
  view.rerender(panel(session));
  await screen.findByText('Review timing');
  expect(timing().getByLabelText('Valid from year')).toHaveValue(7);
  fireEvent.click(screen.getByText('Cancel timing'));
  fireEvent.click(screen.getByText('Edit connections'));
  fireEvent.click(screen.getByText('Add character'));
  fireEvent.change(screen.getByLabelText('Learned in year'), { target: { value: '9' } });
  view.rerender(<div />);
  view.rerender(panel(session));
  expect(await screen.findByLabelText('Learned in year')).toHaveValue(9);
  view.rerender(<div />);
  view.rerender(panel(session));
  await screen.findByText(/learned in 9/);
  expect(screen.queryByText('Review connections')).toBeNull();
  fireEvent.click(screen.getByText('Discard previous fact edit'));
  expect(session.labels()).toEqual([]);
});
