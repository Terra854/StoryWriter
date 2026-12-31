/** Synthetic board and private fact projections for the real author research panel. */
import { act, fireEvent, render, screen, within } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../../shared/api/tauriClient';
import type { Card, PlanningProps } from '../types';
import { coverage } from './coverage';
import { PlanningInsights } from './index';

vi.mock('../../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const invoke = vi.mocked(invokeCommand);
beforeEach(() => invoke.mockReset());

/** Cards include an untracked scene, a moved scene, a planned one and an owner missing from the world. */
function props(): PlanningProps {
  const card: Card = {
    story_id: 's',
    chapter_id: 'ch',
    chapter_title: 'Book opening',
    scene_id: 'a',
    label: 'Part A',
    version: 'v',
    index: 0,
    plan: { pov: 'm', participants: ['m', 'm'] },
    words: 30,
    state: 'written',
  };
  const cards: Card[] = [
    card,
    { ...card, scene_id: null, label: 'Part B', index: 1, plan: {}, words: 10 },
    {
      ...card,
      scene_id: 'c',
      label: 'Part C',
      index: 2,
      plan: { pov: 'lost', participants: ['m', 'o'] },
      words: 20,
    },
    { ...card, scene_id: 'd', label: 'Unwritten', index: null, state: 'planned', words: 0 },
  ];
  const beat = {
    id: 'beat',
    role: 'setup',
    state: 'observed',
    title: 'Start',
    notes: '',
    requires: [],
    related: [],
    scenes: ['a', 'a', 'd', 'gone'].map((scene_id) => ({
      story_id: 's',
      chapter_id: 'old',
      scene_id,
      label: 'Then',
    })),
  };
  const track = {
    id: 'plot',
    story_id: 's',
    story_ids: [],
    kind: 'plot',
    state: 'open',
    title: 'Hidden cost',
    beats: [beat],
  };
  return {
    workspace: {
      project_id: 'p',
      root_path: '/project',
      resolved_root: '/opened',
      world_entries: [
        { id: 'm', name: 'Mara', project_id: 'p' },
        { id: 'o', name: 'Orr', project_id: 'p' },
      ],
    },
    board: { cards, chapters: [{ id: 'ch', title: 'Opening', version: 'v' }], omissions: [] },
    storyId: 's',
    boards: {},
    tabs: [],
    busy: false,
    data: {
      tracks: [
        track,
        { ...track, id: 'thread', title: 'Promise', kind: 'thread', state: 'partial', beats: [] },
        {
          ...track,
          id: 'ended',
          title: 'Left open',
          kind: 'thread',
          state: 'deliberately_open',
          beats: [],
        },
        { ...track, id: 'sibling', story_id: 'other', beats: [] },
      ],
    },
    onOpenScene: vi.fn(),
    onOpenEntry: vi.fn(),
    onOpenPlan: vi.fn(),
    onOpen: vi.fn().mockResolvedValue(true),
  } as unknown as PlanningProps;
}

/** A directed link has a local fact ID, evidence quote and a distinct target. */
const edge = {
  anchor: {
    source: { kind: 'world_fact', project_id: 'p', document_id: 'm' },
    field: 'f',
    quote: 'Attitude: calm',
    title: 'Mara',
  },
  target: 'Orr',
  target_id: 'o',
  status: 'accepted',
  classification: 'accepted',
  reason: 'Verified',
  from: 4,
  from_order: 0,
  to: 9,
  to_order: null,
  label: 'trusts',
};
const history = { checked: 2, total: 2, rows: [edge], invalid: false, truncated: false };

it('counts stable written sources once, separates unwritten scenes and never invents POV', () => {
  const result = coverage(props());
  expect(result.written).toHaveLength(3);
  expect(result.planned).toHaveLength(1);
  expect(result.tagged).toBe(1);
  expect(result.unassigned).toHaveLength(1);
  expect(result.missing).toHaveLength(1);
  expect(result.people[0].scenes.map((c) => c.scene_id)).toEqual(['a', 'c']);
  expect(result.people[0].gap?.between).toEqual(1);
  expect(result.median).toBe(20);
  expect(result.plotted).toHaveLength(1);
  expect(result.stale).toBe(1);
  expect(result.tracks[0].planned).toHaveLength(1);
  expect(result.threads).toHaveLength(2);
  expect(result.open.map((t) => t.track.id)).toEqual(['thread']);
});

it('suppresses unsupported gaps and refuses to substitute a duplicate or detached scene ID', () => {
  const input = props();
  input.board.omissions.push('One unavailable chapter');
  input.board.cards.push({ ...input.board.cards[0], state: 'detached', index: null });
  const result = coverage(input);
  expect(result.excluded).toBe(1);
  expect(result.plotted).toHaveLength(0);
  expect(result.people[0].gap).toBeUndefined();
});

it('opens real plan and scene owners and disables navigation for drafts excluded from the snapshot', () => {
  const input = props();
  const view = render(<PlanningInsights {...input} />);
  expect(invoke).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Hidden cost' }));
  expect(input.onOpenPlan).toHaveBeenCalledWith('plot');
  fireEvent.click(screen.getByRole('button', { name: /Longest gap/ }));
  expect(screen.queryByRole('button', { name: /Part B/ })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: /Part C/ }));
  expect(input.onOpenScene).toHaveBeenCalledWith(input.board.cards[2], {filter:expect.stringMatching(/^gap:/)});
  const tabs = [
    { storyId: 's', documentId: 'ch', kind: 'manuscript', dirty: true },
  ] as PlanningProps['tabs'];
  view.rerender(<PlanningInsights {...input} tabs={tabs} />);
  expect(screen.getByRole('button', { name: /Part C/ }).hasAttribute('disabled')).toBe(true);
});

it('shares directed links and exact fact navigation between the graph and accessible list', async () => {
  const input = props();
  invoke.mockResolvedValue(history);
  const view = render(<PlanningInsights {...input} />);
  fireEvent.change(screen.getByLabelText('Within-year order'), { target: { value: '0' } });
  expect(screen.getByRole('button', { name: 'Load relationships' }).hasAttribute('disabled')).toBe(
    true,
  );
  fireEvent.change(screen.getByLabelText('As of year'), { target: { value: '4' } });
  fireEvent.change(screen.getByLabelText('Viewpoint'), { target: { value: 'm' } });
  fireEvent.click(screen.getByRole('button', { name: 'Load relationships' }));
  const list = await screen.findByRole('list', { name: 'Directed relationships' });
  expect(invoke).toHaveBeenCalledWith('planning_insights', {
    request: {
      project_id: 'p',
      project_path: '/project',
      resolved_root: '/opened',
      cutoff: 4,
      cutoff_order: 0,
      viewpoint_id: 'm',
    },
  });
  expect(view.container.querySelector('svg text')?.textContent).toContain('trusts');
  expect(within(list).getByText('Mara → trusts → Orr')).toBeTruthy();
  fireEvent.click(within(list).getByRole('button', { name: 'Open source fact' }));
  expect(input.onOpen).toHaveBeenCalledWith(edge.anchor);
  fireEvent.change(screen.getByLabelText('Find a relationship'), { target: { value: 'nothing' } });
  expect(screen.queryByRole('list', { name: 'Directed relationships' })).toBeNull();
  expect(view.container.querySelector('svg')).toBeNull();
});

it('changes the cutoff while a load is pending without showing an outdated relationship', async () => {
  let finish!: (value: typeof history) => void;
  invoke.mockImplementationOnce(
    () =>
      new Promise((resolve) => {
        finish = resolve;
      }),
  );
  render(<PlanningInsights {...props()} />);
  fireEvent.click(screen.getByRole('button', { name: 'Load relationships' }));
  fireEvent.change(screen.getByLabelText('As of year'), { target: { value: '3' } });
  await act(async () => {
    finish(history);
  });
  expect(screen.queryByText('Mara → trusts → Orr')).toBeNull();
  expect(screen.queryByRole('list', { name: 'Directed relationships' })).toBeNull();
});

it('drops prior relationship results when the author refreshes the saved board', async () => {
  invoke.mockResolvedValue(history);
  const input = props();
  const view = render(<PlanningInsights {...input} />);
  fireEvent.click(screen.getByRole('button', { name: 'Load relationships' }));
  await screen.findByText('Mara → trusts → Orr');
  view.rerender(<PlanningInsights {...input} board={{ ...input.board }} />);
  expect(screen.queryByRole('list', { name: 'Directed relationships' })).toBeNull();
});
