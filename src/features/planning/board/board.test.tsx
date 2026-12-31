/** Exercise the author controls without an editor, disk writes, or a provider. */
import { fireEvent, render, screen, within, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../../shared/api/tauriClient';
import { createOpenDocumentTab } from '../../editor/multiple-document-tabs.store';
import type { Card, PlanningProps } from '../types';
import { Storyboard } from './index';
import { sequences } from './sequence';

vi.mock('../../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const ipc = vi.mocked(invokeCommand);
const anchor = {
  id: 'siege',
  project_id: 'project',
  title: 'Siege',
  description: 'One',
  date_mode: 'exact',
  year: 100,
  time_order: 0,
  tags: [],
  created_at: '',
  updated_at: '',
};
const scene: Card = {
  story_id: 'book',
  chapter_id: 'a',
  chapter_title: 'First',
  version: 'a1',
  scene_id: 's1',
  index: 0,
  label: 'Arrival',
  plan: { event: 'siege', offset: 2, location: 'pier' },
  words: 100,
  state: 'written',
};

/** Simulate independent reading and world orders and an empty destination. */
function fixture(): PlanningProps {
  const board = {
    cards: [
      scene,
      { ...scene, index: 1, scene_id: 's2', label: 'Flashback', plan: { year: 20 } },
      { ...scene, index: 2, scene_id: null, label: 'Another', plan: { year: 102, time_order: 0 } },
    ],
    chapters: [
      { id: 'a', version: 'a1', title: 'First' },
      { id: 'b', version: 'b1', title: 'Empty' },
    ],
    omissions: [],
  };
  return {
    workspace: {
      project_id: 'project',
      project_name: 'Test',
      root_path: 'root',
      resolved_root: 'real',
      active_story_id: 'book',
      active_document_id: 'a',
      stories: [],
      documents: [],
      timeline_events: [anchor],
    },
    storyId: 'book',
    version: 'v',
    board,
    boards: { book: board },
    tabs: [],
    data: { overviews: [], tracks: [], series: [] },
    busy: false,
    refresh: vi.fn(),
    save: vi.fn(),
    onPublish: vi.fn().mockResolvedValue(undefined),
    onOpenScene: vi.fn(),
    onOpenPlan: vi.fn(),
    onTask: vi.fn(),
    onOpen: vi.fn(),
    onAdvice: vi.fn(),
    onOpenEntry: vi.fn(),
  };
}

beforeEach(() => {
  ipc.mockReset().mockImplementation(async (command) =>
    command === 'read_scene_history'
      ? {
          history: [
            {
              id: 'group',
              kind: 'move',
              created: 'today',
              owners: ['a', 'b'],
              versions: ['a1', 'b1'],
            },
          ],
        }
      : {
          token: 'reviewed',
          changes: [
            {
              id: 'a',
              title: 'First',
              before: 'New',
              after: 'Old',
              previous: [],
              records: [{ id: 's1', index: 0, plan: {} }],
            },
          ],
        },
  );
});

/** Keep the two orders independently addressable in accessibility queries. */
function manuscript() {
  return within(screen.getByRole('region', { name: 'Manuscript order' }));
}

it('keeps prose order independent from ties, inherited zero, missing events and overflow', () => {
  const props = fixture();
  render(<Storyboard {...props} />);
  const world = within(screen.getByRole('region', { name: 'World time' }));
  expect(manuscript().getAllByRole('article')[0]).toHaveTextContent('Arrival');
  expect(world.getAllByRole('article')[0]).toHaveTextContent('Flashback');
  expect(world.getByText('Year 102 · order 0 · tied')).toBeVisible();
  expect(world.getByText('Year 102 · order 0 (inherited)')).toBeVisible();
  expect(world.queryByRole('button', { name: 'Move' })).toBeNull();
  const cards = [
    scene,
    { ...scene, plan: { event: 'missing' } },
    { ...scene, plan: { event: anchor.id, offset: 2147483647 } },
  ];
  expect(sequences(cards, new Map([[anchor.id, anchor]])).world.map((row) => row.year)).toEqual([
    102,
    null,
    null,
  ]);
  expect(
    sequences([scene], new Map([[anchor.id, { ...anchor, date_mode: 'approximate' }]])).world[0]
      .year,
  ).toBeNull();
});

it('reviews an off-page transfer with exact guards, then declines to overwrite a dirty destination', async () => {
  const props = fixture();
  props.board.cards = Array.from({ length: 48 }, (_, i) => ({
    ...scene,
    index: i,
    scene_id: 's' + i,
    label: 'Card ' + i,
  }));
  const ui = render(<Storyboard {...props} />);
  expect(manuscript().getAllByRole('article')).toHaveLength(40);
  fireEvent.click(manuscript().getAllByRole('button', { name: 'Move' })[0]);
  const destination = screen.getByLabelText('Destination chapter');
  expect(destination).toHaveFocus();
  fireEvent.change(destination, { target: { value: 'b' } });
  fireEvent.click(screen.getByText('Review move'));
  await screen.findByText('Save scene change');
  expect(ipc).toHaveBeenCalledWith('review_scene_change', {
    path: 'root',
    token: null,
    request: {
      project: 'project',
      resolvedRoot: 'real',
      story: 'book',
      guards: [
        { id: 'a', version: 'a1' },
        { id: 'b', version: 'b1' },
      ],
      action: { kind: 'move', index: 0, to: 0 },
    },
  });
  const dirty = {
    ...createOpenDocumentTab({
      storyId: 'book',
      documentId: 'b',
      diskVersion: 'b1',
      title: 'Empty',
      content: 'edited',
    }),
    dirty: true,
  };
  ui.rerender(<Storyboard {...props} tabs={[dirty]} />);
  expect(screen.getByText('Save scene change')).toBeDisabled();
  fireEvent.click(screen.getByText('Cancel review'));
  expect(props.onPublish).not.toHaveBeenCalled();
});

it('changes dates through a partial patch with exact event evidence and requires author approval', async () => {
  const props = fixture();
  render(<Storyboard {...props} />);
  fireEvent.click(manuscript().getAllByRole('button', { name: 'Edit date' })[0]);
  fireEvent.change(screen.getByLabelText('Years from event'), { target: { value: '-2' } });
  fireEvent.click(screen.getByText('Review date'));
  await screen.findByText('Save scene change');
  const expected = {
    kind: 'plan',
    index: 0,
    expectedEvent: anchor,
    plan: { event: 'siege', offset: -2, year: null, time_order: null },
  };
  expect(ipc).toHaveBeenCalledWith(
    'review_scene_change',
    expect.objectContaining({ request: expect.objectContaining({ action: expected }) }),
  );
  expect(props.onPublish).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Save scene change'));
  await waitFor(() =>
    expect(props.onPublish).toHaveBeenCalledWith(
      expect.objectContaining({ action: expected }),
      'reviewed',
    ),
  );
  expect(props.refresh).toHaveBeenCalledOnce();
});

it('uses approved native commands for scene identities, unwritten plans and reversible changes', async () => {
  const props = fixture();
  render(<Storyboard {...props} />);
  fireEvent.click(screen.getByText('Assign scene ID'));
  fireEvent.click(await screen.findByText('Cancel review'));
  expect(ipc).toHaveBeenLastCalledWith(
    'review_scene_change',
    expect.objectContaining({
      request: expect.objectContaining({ action: { kind: 'plan', index: 2, plan: {} } }),
    }),
  );
  fireEvent.click(screen.getByText('Plan a scene'));
  fireEvent.change(screen.getByLabelText('Working title'), { target: { value: 'Oath' } });
  fireEvent.click(screen.getByText('Review planned scene'));
  fireEvent.click(await screen.findByText('Cancel review'));
  expect(ipc).toHaveBeenLastCalledWith(
    'review_scene_change',
    expect.objectContaining({
      request: expect.objectContaining({
        action: { kind: 'plan', unwritten: true, title: 'Oath' },
      }),
    }),
  );
  fireEvent.click(screen.getByText('Cancel'));
  fireEvent.click(screen.getByText('Scene history'));
  fireEvent.click(await screen.findByText('Review undo'));
  fireEvent.click(await screen.findByText('Save scene change'));
  await waitFor(() =>
    expect(props.onPublish).toHaveBeenCalledWith(
      expect.objectContaining({
        action: { kind: 'undo', group: 'group' },
        guards: [
          { id: 'a', version: 'a1' },
          { id: 'b', version: 'b1' },
        ],
      }),
      'reviewed',
    ),
  );
});

it('keeps omissions visible and copied identities blocked, and discards pending previews on project switch', async () => {
  const props = fixture();
  const ui = render(
    <Storyboard {...props} board={{ ...props.board, omissions: ['Unavailable chapter'] }} />,
  );
  expect(screen.getByText('Unavailable chapter')).toBeVisible();
  expect(screen.getByText('Assign scene ID')).toBeDisabled();
  ui.rerender(
    <Storyboard
      {...props}
      board={{ ...props.board, cards: [...props.board.cards, { ...scene, state: 'ambiguous' }] }}
    />,
  );
  expect(screen.getByText('Assign scene ID')).toBeDisabled();
  ui.rerender(<Storyboard {...props} />);
  fireEvent.click(screen.getByText('Assign scene ID'));
  await screen.findByText('Save scene change');
  ui.rerender(<Storyboard {...props} workspace={{ ...props.workspace, project_id: 'other' }} />);
  expect(screen.queryByText('Save scene change')).toBeNull();
  expect(props.onPublish).not.toHaveBeenCalled();
});

/** A detached link remains untouched until an author accepts the exact native match. */
it('reviews detached scene evidence without guessing the owner from its caption', async () => {
  const props = fixture();
  props.board.cards.push({ ...scene, index: null, state: 'detached', scene_id: 'old' });
  render(<Storyboard {...props} />);
  fireEvent.click(manuscript().getByRole('button', { name: 'Review original match' }));
  await screen.findByText(/Reconnect original scene/);
  expect(ipc).toHaveBeenCalledWith('review_scene_change', {
    path: 'root',
    token: null,
    request: {
      project: 'project',
      resolvedRoot: 'real',
      story: 'book',
      guards: [{ id: 'a', version: 'a1' }],
      action: { kind: 'plan', repair: 'old' },
    },
  });
  expect(props.onPublish).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Cancel review'));
  expect(props.onPublish).not.toHaveBeenCalled();
});
