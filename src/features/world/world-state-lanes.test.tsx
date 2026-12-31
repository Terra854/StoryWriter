/** Exercise the actual timeline's event editor and its bounded native world-state projection. */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { TimelineMode } from '../../app/StoryWriterUI';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace, WorkspaceTimelineEvent } from '../workspace/projectWorkspace.types';
import { WorldStateLanes } from './world-state-lanes';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));

const workspace: ProjectWorkspace = {
  project_id: 'project',
  project_name: 'Chronology',
  root_path: '/alias',
  resolved_root: '/real',
  active_story_id: null,
  active_document_id: null,
  stories: [],
  documents: [],
  world_entries: ['Gate', 'Scout', 'Crown'].map((id) => ({
    id,
    project_id: 'project',
    name: id,
    aliases: [],
    category_id: 'type',
    summary: '',
    status: 'draft',
    notes_path: id + '.md',
    pinned: false,
  })),
};
const anchor = { field: 'key', quote: 'key: open', after: '' };
const result = {
  lanes: [
    {
      id: 'Gate',
      name: 'Gate',
      rows: [
        { anchor, known: true, reason: 'Learned in year 4.' },
        { anchor: { field: 'door', quote: 'door: red' }, known: false, reason: 'Approved.' },
      ],
      withheld: { future: 1, not_known: 2, disputed: 1 },
      omitted: 3,
    },
  ],
  skipped: ['Crown'],
  partial: false,
};

/** An explicit viewpoint must never turn unrestricted evidence into knowledge. */
it('shows inspected coverage, separate authority, source jumps and generic withheld counts', async () => {
  vi.mocked(invokeCommand).mockResolvedValueOnce(result);
  const onOpen = vi.fn().mockResolvedValue(false);
  render(<WorldStateLanes workspace={workspace} year={8} onOpen={onOpen} />);
  fireEvent.change(screen.getByLabelText('Add entry'), { target: { value: 'Crown' } });
  fireEvent.change(screen.getByLabelText('Viewpoint'), { target: { value: 'Scout' } });
  fireEvent.change(screen.getByLabelText('Cutoff order'), { target: { value: '0' } });
  fireEvent.click(screen.getByText('Inspect saved facts'));
  expect(await screen.findByText('Confirmed knowledge')).toBeVisible();
  expect(screen.getByText('Unrestricted · knowledge unconfirmed')).toBeVisible();
  expect(screen.getByText(/1 later than cutoff/)).toHaveTextContent(
    '2 knowledge not established by cutoff',
  );
  expect(screen.getByText(/1 of 2 selected lanes/)).toBeVisible();
  expect(screen.getByText(/Skipped Crown/)).toBeVisible();
  expect(screen.getByText(/3 additional eligible facts/)).toBeVisible();
  expect(invokeCommand).toHaveBeenCalledWith('world_state_lanes', {
    request: {
      project_id: 'project',
      project_path: '/alias',
      resolved_root: '/real',
      entry_ids: ['Gate', 'Crown'],
      year: 8,
      cutoff_order: 0,
      viewpoint_id: 'Scout',
    },
  });
  fireEvent.click(screen.getAllByText('Open source fact')[0]);
  expect(onOpen).toHaveBeenCalledWith(anchor);
  expect(await screen.findByRole('alert')).toHaveTextContent('source could not be verified');
  expect(screen.queryByText('key: open')).toBeNull();
});

/** Changing a filter immediately revokes an outstanding result, even if the author changes back. */
it('drops a late response on changing the cutoff and refuses invalid dates', async () => {
  let resolve!: (value: typeof result) => void;
  vi.mocked(invokeCommand).mockReturnValueOnce(
    new Promise((r) => {
      resolve = r;
    }),
  );
  render(<WorldStateLanes workspace={workspace} year={8} onOpen={vi.fn()} />);
  fireEvent.click(screen.getByText('Inspect saved facts'));
  fireEvent.change(screen.getByLabelText('Cutoff year'), { target: { value: '' } });
  await act(async () => resolve(result));
  expect(screen.queryByText('key: open')).toBeNull();
  expect(screen.getByText('Inspect saved facts')).toBeDisabled();
  fireEvent.change(screen.getByLabelText('Cutoff year'), { target: { value: '8' } });
  expect(screen.queryByText('key: open')).toBeNull();
});

const event: WorkspaceTimelineEvent = {
  id: 'e1',
  project_id: 'project',
  title: 'Siege',
  description: '',
  year: 5,
  date_mode: 'exact',
  tags: [],
  created_at: 'then',
  updated_at: 'now',
};

/** Drive the sidebar itself so a draft seeding regression cannot be hidden by API normalization. */
function timeline(other: WorkspaceTimelineEvent) {
  const onUpdateEvent = vi.fn().mockResolvedValue(undefined);
  const onCreateEvent = vi.fn().mockResolvedValue(undefined);
  const props = {
    viewYear: 99,
    setViewYear: vi.fn(),
    workspace,
    events: [event, other],
    stories: [],
    onUpdateEvent,
    onCreateEvent,
    onOpenCitation: vi.fn(),
  };
  render(<TimelineMode {...props} />);
  return { onUpdateEvent, onCreateEvent };
}

describe('timeline sidebar', () => {
  it('keeps uncertain years off the exact timeline and protects an event draft during inspection', async () => {
    vi.mocked(invokeCommand).mockResolvedValueOnce(result);
    timeline({ ...event, id: 'e2', title: 'Wind', date_mode: 'approximate', year: 4 });
    expect(screen.queryByRole('button', { name: /Wind.*double-click/i })).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: /Wind.*approximate/i }));
    fireEvent.click(screen.getByText('Inspect saved facts'));
    expect(
      await screen.findByText('Finish the event draft before opening a source.'),
    ).toBeVisible();
    expect(screen.getAllByText('Open source fact')[0]).toBeDisabled();
    fireEvent.click(screen.getByRole('button', { name: 'New event' }));
    expect(screen.getAllByText('Open source fact')[0]).toBeEnabled();
  });

  it('retains a blank approximate date when only the title is changed', async () => {
    const original = { ...event, id: 'e2', title: 'Rain', year: null, date_mode: 'approximate' };
    const { onUpdateEvent } = timeline(original);
    expect(screen.getByRole('region', { name: 'World-state lanes' })).toBeVisible();
    fireEvent.click(screen.getByRole('button', { name: /Rain.*approximate/i }));
    expect(screen.getByLabelText('Year')).toHaveValue(null);
    fireEvent.change(screen.getByLabelText(/^(Edit|New) event$/), { target: { value: 'Storm' } });
    fireEvent.click(screen.getByText('Save event'));
    await waitFor(() =>
      expect(onUpdateEvent).toHaveBeenCalledWith(
        { ...original, title: 'Storm', relative_to_event_id: null, time_order: null },
        original,
      ),
    );
  });

  it('creates a relative dependency without inferring a year and repairs an orphaned one', async () => {
    const original = {
      ...event,
      id: 'e2',
      title: 'Return',
      year: null,
      date_mode: 'relative',
      relative_to_event_id: 'missing',
    };
    const { onUpdateEvent, onCreateEvent } = timeline(original);
    fireEvent.change(screen.getByLabelText(/^(Edit|New) event$/), { target: { value: 'Journey' } });
    fireEvent.change(screen.getByLabelText('Date mode'), { target: { value: 'relative' } });
    fireEvent.change(screen.getByLabelText('Parent event'), { target: { value: 'e1' } });
    fireEvent.click(screen.getByText('Create event'));
    await waitFor(() =>
      expect(onCreateEvent).toHaveBeenCalledWith(
        expect.objectContaining({ date_mode: 'relative', relative_to_event_id: 'e1', year: null }),
      ),
    );
    fireEvent.click(screen.getByRole('button', { name: /Return.*missing event/i }));
    expect(screen.getByLabelText('Parent event')).toHaveValue('missing');
    fireEvent.change(screen.getByLabelText('Parent event'), { target: { value: 'e1' } });
    fireEvent.click(screen.getByText('Save event'));
    await waitFor(() =>
      expect(onUpdateEvent).toHaveBeenCalledWith(
        { ...original, time_order: null, relative_to_event_id: 'e1' },
        original,
      ),
    );
  });
});
