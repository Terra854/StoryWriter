/** Local navigation must never restore a nearby scene, duplicate title or a different project. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { createHash, webcrypto } from 'node:crypto';
import { invokeCommand } from '../../shared/api/tauriClient';
import { createOpenDocumentTab } from '../editor/multiple-document-tabs.store';
import { sceneRanges } from '../editor/scene-boundaries';
import { newReviewItem } from '../review/library';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { newBeat, newTrack } from './studio/model';
import { PlanningContext } from './context';
import { PlanningWorkspace } from './index';
import { PlanningSourceButton } from './source-button';
import {
  planOwner,
  resolveTarget,
  taskTarget,
  rememberScene,
  type PlanningTarget,
} from './navigation';
import type { BoardData, Card } from './types';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const ipc = vi.mocked(invokeCommand);
const workspace = {
  project_id: 'project',
  project_name: 'Book',
  root_path: 'path',
  resolved_root: 'root',
  stories: [{ id: 's', project_id: 'project', name: 'Story' }],
  documents: [{ id: 'c', story_id: 's', title: 'Chapter' }],
} as ProjectWorkspace;
const content = 'A😀\r\n\r\n---\r\n\r\nLast scene';
const ranges = sceneRanges(content);
const tab = createOpenDocumentTab({
  storyId: 's',
  documentId: 'c',
  title: 'Chapter',
  content,
  diskVersion: 'v',
});
const card: Card = {
  story_id: 's',
  chapter_id: 'c',
  chapter_title: 'Chapter',
  version: 'v',
  scene_id: 'scene',
  index: 1,
  label: 'Arrival',
  state: 'written',
  words: 2,
  plan: { title: 'Arrival' },
  ...ranges[1],
};
const board: BoardData = {
  cards: [card],
  omissions: [],
  chapters: [{ id: 'c', title: 'Chapter', version: 'v' }],
};
const track = {
  ...newTrack('s', 'thread'),
  title: 'Private promise',
  beats: Array.from({ length: 30 }, (_, i) => newBeat('Beat ' + (i + 1))),
};
const beat = track.beats[28];
beat.scenes = [{ story_id: 's', scene_id: 'scene', chapter_id: 'old', label: 'Before move' }];
const data = { tracks: [track], series: [], overviews: [] };
const view = { data, version: 'plan', boards: { s: board } };
const item = {
  ...newReviewItem('s', 'task'),
  id: 'task',
  title: 'Follow up',
  origin: 'planning',
  origin_key: JSON.stringify([track.id, beat.id]),
};
const contextProps = {
  workspace,
  tab,
  position: content.replace(/\r/g, '').indexOf('Last'),
  onOpenPlan: vi.fn(),
  onOpenTask: vi.fn(),
};

afterEach(() => {
  vi.unstubAllGlobals();
});

beforeEach(() => {
  vi.clearAllMocks();
  ipc.mockImplementation(async (command) => {
    if (command === 'read_storyboard') return board;
    if (command === 'read_planning') return { version: view.version, data };
    if (command === 'read_editorial') return { version: 'tasks', items: [item] };
    if (command === 'read_story_scenes')
      return {
        chapters: [
          {
            id: 'c',
            version: 'v',
            body: content,
            records: [{ index: 1, id: 'scene', plan: { notes: 'Private synopsis' } }],
          },
        ],
      };
    throw Error('Unexpected IPC ' + command);
  });
});

it('reads only when expanded and associates LF cursor positions with the saved CRLF scene', async () => {
  const ui = render(<PlanningContext {...contextProps} />);
  expect(ipc).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Scene planning'));
  expect(await screen.findByText('Private synopsis')).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: /Private promise.*Beat 29/ }));
  const target = contextProps.onOpenPlan.mock.calls[0][0];
  expect(target).toMatchObject({
    storyId: 's',
    section: 'studio',
    trackId: track.id,
    beatId: beat.id,
  });
  expect(JSON.stringify(target)).not.toContain('Private');
  fireEvent.click(screen.getByRole('button', { name: 'Follow up' }));
  expect(contextProps.onOpenTask).toHaveBeenCalledWith('task', 's');
  ui.rerender(<PlanningContext {...contextProps} tab={{ ...tab, dirty: true }} />);
  expect(screen.queryByText('Private synopsis')).not.toBeInTheDocument();
  expect(screen.getByText(/Unsaved/)).toBeInTheDocument();
  expect(ipc.mock.calls.every(([name]) => name.startsWith('read_'))).toBe(true);
});

it('refuses changed, ambiguous and foreign scene origins without title matching', () => {
  const target = rememberScene(workspace, 'studio', 's', card, {
    trackId: track.id,
    beatId: beat.id,
  });
  expect(resolveTarget(target, workspace, view, [tab])?.card).toEqual(card);
  expect(resolveTarget(target, { ...workspace, resolved_root: 'copy' }, view, [tab])).toBeNull();
  expect(resolveTarget(target, workspace, view, [{ ...tab, dirty: true }])).toBeNull();
  const stale = { ...view, boards: { s: { ...board, cards: [{ ...card, version: 'changed' }] } } };
  expect(resolveTarget(target, workspace, stale, [])).toBeNull();
  const ambiguous = {
    ...view,
    boards: { s: { ...board, cards: [card, { ...card, chapter_id: 'copy' }] } },
  };
  expect(resolveTarget(target, workspace, ambiguous, [])).toBeNull();
});

it('matches only canonical task origins owned by the selected story and exact track', () => {
  const target = taskTarget(workspace, item)!;
  expect(target.owner).toBe(planOwner(workspace));
  expect(resolveTarget(target, workspace, view, [])?.target.beatId).toBe(beat.id);
  expect(taskTarget(workspace, { ...item, origin_key: '[1]' })).toBeNull();
  expect(taskTarget(workspace, { ...item, origin: 'author' })).toBeNull();
  expect(resolveTarget({ ...target, beatId: 'missing' }, workspace, view, [])).toBeNull();
  expect(resolveTarget({ ...target, storyId: 'other' }, workspace, view, [])).toBeNull();
  expect(
    resolveTarget(
      target,
      workspace,
      { ...view, data: { ...data, tracks: [{ ...track, id: 'new' }] } },
      [],
    ),
  ).toBeNull();
});

it('opens the precise task beat beyond the initial studio page and restores keyboard focus', async () => {
  const onOpen = vi.fn();
  const ui = render(<PlanningSourceButton workspace={workspace} item={item} onOpenPlan={onOpen} />);
  fireEvent.click(screen.getByText('Open planning beat'));
  const initialTarget: PlanningTarget = onOpen.mock.calls[0][0];
  ui.unmount();
  render(
    <PlanningWorkspace
      {...{
        workspace,
        initialTarget,
        tabs: [tab],
        onJump: vi.fn(),
        onClose: vi.fn(),
        onOpen: vi.fn(),
        onOpenEntry: vi.fn(),
        onPublish: vi.fn(),
      }}
    />,
  );
  await waitFor(() => expect(screen.getByText('29. Beat 29').closest('article')).toHaveFocus());
  expect(screen.queryByText('1. Beat 1')).not.toBeInTheDocument();
});

/** A late board cannot trigger a second, more private chapter read after the author leaves. */
it('drops an outstanding private read when the chapter becomes dirty', async () => {
  let finish!: (value: BoardData) => void;
  ipc.mockImplementationOnce(
    () =>
      new Promise<BoardData>((resolve) => {
        finish = resolve;
      }),
  );
  const ui = render(<PlanningContext {...contextProps} />);
  fireEvent.click(screen.getByText('Scene planning'));
  await waitFor(() => expect(ipc).toHaveBeenCalledTimes(3));
  ui.rerender(<PlanningContext {...contextProps} tab={{ ...tab, dirty: true }} />);
  finish(board);
  await waitFor(() => expect(screen.getByText(/Unsaved/)).toBeInTheDocument());
  expect(ipc.mock.calls.map(([name]) => name)).not.toContain('read_story_scenes');
  expect(screen.queryByText('Private synopsis')).not.toBeInTheDocument();
});

/** Closing and reopening the board restores the exact source column and card. */
it('remembers a successful world-order jump and refuses stale focus when reopened', async () => {
  const onRemember = vi.fn();
  const props = {
    workspace,
    tabs: [tab],
    onJump: vi.fn(),
    onClose: vi.fn(),
    onOpen: vi.fn(),
    onOpenEntry: vi.fn(),
    onPublish: vi.fn(),
    onRemember,
  };
  const ui = render(<PlanningWorkspace {...props} />);
  // jsdom omits showModal and a closed dialog cannot contain an accessible button.
  ui.container.querySelector('dialog')!.open = true;
  await screen.findByText('Edit overview');
  fireEvent.click(screen.getByRole('button', { name: 'Storyboard' }));
  const buttons = await screen.findAllByRole('button', { name: 'Open scene' });
  ipc.mockResolvedValueOnce({ content, story_id: 's', document_id: 'c', disk_version: 'v' });
  fireEvent.click(buttons[1]);
  await waitFor(() => expect(onRemember).toHaveBeenCalledTimes(1));
  const saved = onRemember.mock.calls[0][0];
  expect(saved).toMatchObject({
    owner: planOwner(workspace),
    storyId: 's',
    section: 'board',
    axis: 1,
    scene: { scene_id: 'scene', version: 'v' },
  });
  expect(props.onJump).toHaveBeenCalledWith(card, content, ranges[1].start, ranges[1].end);
  ui.unmount();
  const returned = render(<PlanningWorkspace {...props} initialTarget={saved} />);
  returned.container.querySelector('dialog')!.open = true;
  const reopened = await screen.findAllByRole('button', { name: 'Open scene' });
  expect(reopened[1]).toHaveFocus();
  returned.unmount();
  render(<PlanningWorkspace {...props} initialTarget={saved} tabs={[{ ...tab, dirty: true }]} />);
  expect(await screen.findByText(/original plan or scene changed/)).toBeInTheDocument();
  expect(props.onJump).toHaveBeenCalledTimes(1);
});

/** The title may still exist after the requested beat was removed. Never select its namesake. */
it('reports a missing planning task source instead of selecting nearby work', async () => {
  const target = { ...taskTarget(workspace, item)!, beatId: 'deleted' };
  render(
    <PlanningWorkspace
      {...{
        workspace,
        initialTarget: target,
        tabs: [tab],
        onJump: vi.fn(),
        onClose: vi.fn(),
        onOpen: vi.fn(),
        onOpenEntry: vi.fn(),
        onPublish: vi.fn(),
      }}
    />,
  );
  expect(await screen.findByText(/original plan or scene changed/)).toBeInTheDocument();
  expect(screen.getByText('Edit overview')).toBeInTheDocument();
  expect(screen.queryByText('Edit thread')).not.toBeInTheDocument();
});

/** A quotation elsewhere in the book, even one with identical text, is not an active-scene task. */
it('includes only open, current passage tasks and reuses the snapshot on cursor movement', async () => {
  vi.stubGlobal('crypto', webcrypto);
  const anchor = {
    source: { project_id: 'project', kind: 'manuscript', story_id: 's', document_id: 'c' },
    field: 'body',
    version: createHash('sha256').update(content).digest('hex'),
    quote: 'Last scene',
    ...ranges[1],
  };
  const passage = {
    ...newReviewItem('s', 'task'),
    id: 'passage',
    title: 'Check passage',
    document_id: 'c',
    anchor,
  };
  const read = ipc.getMockImplementation()!;
  ipc.mockImplementation(async (command, args) =>
    command === 'read_editorial'
      ? {
          version: 'tasks',
          items: [
            passage,
            { ...passage, id: 'done', title: 'Closed', status: 'done' },
            { ...passage, id: 'old', title: 'Stale', anchor: { ...anchor, version: 'old' } },
            {
              ...passage,
              id: 'wrong',
              title: 'Different source',
              anchor: { ...anchor, source: { ...anchor.source, project_id: 'other' } },
            },
          ],
        }
      : read(command, args),
  );
  const ui = render(<PlanningContext {...contextProps} />);
  fireEvent.click(screen.getByText('Scene planning'));
  expect(await screen.findByText('Check passage')).toBeInTheDocument();
  expect(screen.getByText('1 open revision task')).toBeInTheDocument();
  ui.rerender(<PlanningContext {...contextProps} position={0} />);
  expect(screen.queryByText('Check passage')).not.toBeInTheDocument();
  ui.rerender(<PlanningContext {...contextProps} />);
  expect(screen.getByText('Check passage')).toBeInTheDocument();
  expect(ipc).toHaveBeenCalledTimes(4);
});

/** A task for the whole thread has no beat. Focus its own heading, with no invented beat. */
it('focuses the track itself when the originating task covers the full thread', async () => {
  const initialTarget = taskTarget(workspace, {
    ...item,
    origin_key: JSON.stringify([track.id, null]),
  });
  render(
    <PlanningWorkspace
      {...{
        workspace,
        initialTarget,
        tabs: [tab],
        onJump: vi.fn(),
        onClose: vi.fn(),
        onOpen: vi.fn(),
        onOpenEntry: vi.fn(),
        onPublish: vi.fn(),
      }}
    />,
  );
  await waitFor(() =>
    expect(screen.getByText('Private promise', { selector: 'h3' })).toHaveFocus(),
  );
});
