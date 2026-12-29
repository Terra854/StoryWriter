/** Exercise the real sidebar against temporary, versioned fact records at the desktop boundary. */
import { fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { WorldFactReview } from './world-fact-review';
import { readConnections } from './fact-connections.store';
import type { FactStoryContext } from './edit-world-entries.types';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const invoke = vi.mocked(invokeCommand);
const owner = { id: 'port', name: 'Harbor', project_id: 'project' };
const person = { id: 'pilot', name: 'Pilot', project_id: 'project' };
const other = { id: 'river', name: 'River', project_id: 'project' };
const props = {
  projectPath: 'local',
  entryId: 'port',
  dirty: false,
  onSaved: vi.fn(),
  onOpenSource: vi.fn(),
};
const links: FactStoryContext = {
  known_by: [{ entry_id: 'pilot', learned_year: 12 }],
  relationships: [{ entry_id: 'river', label: 'downstream of' }],
  caused_by: [{ entry_id: 'river', fact_id: 'storm' }],
};

/** Only the accepted, earlier cause is usable, even though the entries share a project. */
function record(story_context?: FactStoryContext) {
  return {
    entry: owner,
    disk_version: 'v1',
    workspace: { world_entries: [owner, person, other] },
    facts: [
      {
        id: 'closure',
        predicate: 'Status',
        value: 'Closed',
        status: 'accepted',
        source: 'Ledger',
        valid_from: 10,
        story_context,
      },
    ],
    notes: '',
  };
}
const external = {
  ...record(),
  entry: other,
  disk_version: 'rv1',
  facts: [
    {
      id: 'storm',
      predicate: 'Rain',
      value: 'Flood',
      source: 'Log',
      valid_from: 8,
      status: 'canon',
    },
    { id: 'future', predicate: 'Tomorrow', value: 'Later', valid_from: 20, status: 'accepted' },
    { id: 'rumor', predicate: 'Rumor', value: 'Suspicion', valid_from: 4, status: 'proposed' },
  ],
};

beforeEach(() => {
  invoke.mockReset();
  props.onSaved.mockReset();
});

/** Shared label-based interactions exercise the accessible controls. */
function choose(label: string, value: string) {
  fireEvent.change(screen.getByLabelText(label), { target: { value } });
}

it('reviews learned years, named relationships and guarded external evidence before saving', async () => {
  invoke
    .mockResolvedValueOnce(record())
    .mockResolvedValueOnce(external)
    .mockResolvedValueOnce({ ...record(links), disk_version: 'v2' });
  render(<WorldFactReview {...props} />);
  fireEvent.click(await screen.findByText('Edit connections'));
  fireEvent.click(screen.getByText('Add character'));
  choose('Character 1', 'pilot');
  choose('Learned in year', '7');
  fireEvent.click(screen.getByText('Review connections'));
  expect(screen.getByRole('alert')).toHaveTextContent(/before its start year/);
  choose('Learned in year', '12');
  fireEvent.click(screen.getByText('Add relationship'));
  choose('Related entry 1', 'river');
  choose('Relationship from Harbor', ' downstream of ');
  fireEvent.click(screen.getByText('Add cause'));
  expect(screen.getByText('No eligible cause in this entry.')).toBeVisible();
  choose('Cause entry 1', 'river');
  await screen.findByRole('option', { name: /Rain: Flood/ });
  const candidates = within(screen.getByLabelText('Causing fact 1'));
  expect(candidates.queryByRole('option', { name: /Tomorrow|Rumor/ })).toBeNull();
  choose('Causing fact 1', 'storm');
  fireEvent.click(screen.getByText('Review connections'));
  expect(screen.getByText('Review connections')).toHaveFocus();
  expect(screen.getByText('Known by Pilot from year 12')).toBeVisible();
  expect(screen.getByText(/Caused by · River · Rain: Flood · Log/)).toBeVisible();
  expect(screen.getByText('Relationship · downstream of · River')).toBeVisible();
  expect(invoke).toHaveBeenCalledTimes(2);
  fireEvent.click(screen.getByText('Back to editing'));
  expect(screen.getByLabelText('Learned in year')).toHaveValue(12);
  fireEvent.click(screen.getByText('Review connections'));
  fireEvent.click(screen.getByText('Save connections'));
  await screen.findByText('Fact connections saved.');
  expect(invoke).toHaveBeenLastCalledWith('review_world_fact', {
    request: {
      project_path: 'local',
      entry_id: 'port',
      expected_disk_version: 'v1',
      action: 'context',
      fact_id: 'closure',
      story_context: links,
      cause_versions: { river: 'rv1' },
    },
  });
  expect(props.onSaved).toHaveBeenCalledOnce();
});

it('shows the effect of removing every connection and blocks a dirty or stale confirmation', async () => {
  invoke
    .mockResolvedValueOnce(record(links))
    .mockResolvedValueOnce(external)
    .mockRejectedValueOnce(Error('save_conflict'));
  const view = render(<WorldFactReview {...props} />);
  fireEvent.click(await screen.findByText('Edit connections'));
  await screen.findByRole('option', { name: /Rain: Flood/ });
  for (const label of ['Remove character 1', 'Remove relationship 1', 'Remove cause 1'])
    fireEvent.click(screen.getByText(label));
  fireEvent.click(screen.getByText('Review connections'));
  expect(screen.getByText(/No viewpoint restriction/)).toBeVisible();
  view.rerender(<WorldFactReview {...props} dirty />);
  expect(screen.getByText('Save connections')).toBeDisabled();
  view.rerender(<WorldFactReview {...props} />);
  fireEvent.click(screen.getByText('Save connections'));
  expect(await screen.findByRole('alert')).toHaveTextContent('save_conflict');
  expect(invoke).toHaveBeenLastCalledWith('review_world_fact', {
    request: expect.objectContaining({
      cause_versions: {},
      story_context: { known_by: [], relationships: [], caused_by: [] },
    }),
  });
  expect(props.onSaved).not.toHaveBeenCalled();
  expect(screen.getByText('Save connections')).toBeDisabled();
});

it('waits for the selected viewpoint and year before showing eligibility', async () => {
  const scene = { mode: 'scene' as const, cutoff: 12, viewpoint_id: 'pilot' };
  const known = {
    eligible: true,
    viewpoint_known: true,
    reason: 'Learned in year 12.',
    classification: 'accepted',
  };
  invoke.mockResolvedValueOnce({ ...record(links), assessments: [known] }).mockResolvedValueOnce({
    ...record(links),
    assessments: [
      {
        eligible: false,
        viewpoint_known: false,
        classification: 'not_known',
        reason: 'Not yet learned.',
      },
    ],
  });
  const view = render(<WorldFactReview {...props} scene={scene} />);
  await screen.findByText(/Eligible for this scene · Viewpoint knows/);
  view.rerender(<WorldFactReview {...props} scene={{ ...scene, cutoff: 11 }} />);
  expect(screen.queryByText(/Eligible for this scene/)).toBeNull();
  await screen.findByText('Not yet learned.');
  expect(
    screen.getByText(/Excluded from this scene · Viewpoint knowledge unconfirmed/),
  ).toBeVisible();
  expect(invoke).toHaveBeenLastCalledWith(
    'read_world_entry',
    expect.objectContaining({ temporal: { ...scene, cutoff: 11 } }),
  );
});

it('protects malformed records and does not attach links to an ambiguous identity', async () => {
  const bad = record();
  bad.facts.push({ ...bad.facts[0] });
  invoke.mockResolvedValueOnce(bad);
  render(<WorldFactReview {...props} />);
  await waitFor(() => expect(screen.getAllByRole('article')).toHaveLength(2));
  expect(screen.queryByText('Edit connections')).toBeNull();
  expect(
    readConnections({ ...bad.facts[0], story_context: { ...links, known_by: [null] as never[] } }),
  ).toBeNull();
});

/** A within-year policy change must invalidate the old knowledge assessment immediately. */
it('refreshes knowledge at a different order in the same year', async () => {
  const learned = {
    ...links,
    known_by: [{ entry_id: 'pilot', learned_year: 12, learned_order: 3 }],
  };
  invoke
    .mockResolvedValueOnce({
      ...record(learned),
      assessments: [
        { eligible: true, viewpoint_known: true, classification: 'accepted', reason: 'Known now' },
      ],
    })
    .mockResolvedValueOnce({
      ...record(learned),
      assessments: [
        {
          eligible: false,
          viewpoint_known: false,
          classification: 'not_known',
          reason: 'Too early',
        },
      ],
    });
  const scene = { mode: 'scene' as const, cutoff: 12, cutoff_order: 3, viewpoint_id: 'pilot' };
  const view = render(<WorldFactReview {...props} scene={scene} />);
  await screen.findByText('Known now');
  expect(screen.getByText('Known by Pilot from year 12 · order 3')).toBeVisible();
  view.rerender(<WorldFactReview {...props} scene={{ ...scene, cutoff_order: 0 }} />);
  expect(screen.queryByText('Known now')).toBeNull();
  await screen.findByText('Too early');
  expect(invoke).toHaveBeenLastCalledWith(
    'read_world_entry',
    expect.objectContaining({ temporal: { ...scene, cutoff_order: 0 } }),
  );
});

it('reviews ordered fact validity separately from links before saving', async () => {
  invoke.mockResolvedValueOnce(record()).mockResolvedValueOnce({ ...record(), disk_version: 'v2' });
  render(<WorldFactReview {...props} />);
  fireEvent.click(await screen.findByText('Edit timing'));
  const editor = within(screen.getByRole('form', { name: 'Edit fact timing' }));
  fireEvent.change(editor.getByLabelText('Valid from order'), { target: { value: '3' } });
  fireEvent.change(editor.getByLabelText('Valid through year'), { target: { value: '10' } });
  fireEvent.change(editor.getByLabelText('Valid through order'), { target: { value: '2' } });
  fireEvent.click(editor.getByText('Review timing'));
  expect(editor.getByRole('alert')).toHaveTextContent(/before/);
  fireEvent.change(editor.getByLabelText('Valid from order'), { target: { value: '0' } });
  fireEvent.click(editor.getByText('Review timing'));
  expect(invoke).toHaveBeenCalledTimes(1);
  fireEvent.click(editor.getByText('Save timing'));
  await screen.findByText('Fact timing saved.');
  expect(invoke).toHaveBeenLastCalledWith('review_world_fact', {
    request: {
      action: 'timing',
      project_path: 'local',
      entry_id: 'port',
      expected_disk_version: 'v1',
      fact_id: 'closure',
      valid_from: 10,
      valid_from_order: 0,
      valid_to: 10,
      valid_to_order: 2,
    },
  });
});

/** A character cannot know a same-year fact before it starts. Equal authored positions are valid. */
it('prevents premature knowledge and submits the exact reviewed learning order', async () => {
  const original = record();
  const reviewed = { ...original, facts: [{ ...original.facts[0], valid_from_order: 2 }] };
  invoke.mockResolvedValueOnce(reviewed).mockResolvedValueOnce({ ...reviewed, disk_version: 'v2' });
  render(<WorldFactReview {...props} />);
  fireEvent.click(await screen.findByText('Edit connections'));
  fireEvent.click(screen.getByText('Add character'));
  choose('Character 1', 'pilot');
  choose('Learned in year', '10');
  choose('Learned at order', '1');
  fireEvent.click(screen.getByText('Review connections'));
  expect(screen.getByRole('alert')).toHaveTextContent(/before its starting order/);
  choose('Learned at order', '2');
  fireEvent.click(screen.getByText('Review connections'));
  expect(screen.getByText('Known by Pilot from year 10 · order 2')).toBeVisible();
  fireEvent.click(screen.getByText('Save connections'));
  await screen.findByText('Fact connections saved.');
  expect(invoke).toHaveBeenLastCalledWith('review_world_fact', {
    request: expect.objectContaining({
      action: 'context',
      story_context: expect.objectContaining({
        known_by: [{ entry_id: 'pilot', learned_year: 10, learned_order: 2 }],
      }),
    }),
  });
});

it('requires a corresponding year for proposed order and preserves zero', async () => {
  invoke.mockResolvedValueOnce(record()).mockResolvedValueOnce({ ...record(), disk_version: 'v2' });
  render(<WorldFactReview {...props} />);
  await screen.findByText('Edit timing');
  choose('Fact predicate', 'Signal');
  choose('Fact value', 'Red');
  choose('Named source', 'Ledger');
  choose('Valid from order', '0');
  fireEvent.click(screen.getByText('Propose fact'));
  expect(screen.getByRole('alert')).toHaveTextContent(/corresponding year/);
  expect(invoke).toHaveBeenCalledTimes(1);
  choose('Valid from year', '5');
  fireEvent.click(screen.getByText('Propose fact'));
  await screen.findByText('Proposed for review.');
  expect(invoke).toHaveBeenLastCalledWith('review_world_fact', {
    request: expect.objectContaining({
      action: 'propose',
      valid_from: 5,
      valid_from_order: 0,
      valid_to: null,
      valid_to_order: null,
    }),
  });
});
