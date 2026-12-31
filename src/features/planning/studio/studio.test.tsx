/** Exercise private author decisions independently of prose, world facts and AI. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import type { PlanningProps, Track } from '../types';
import { Studio } from './index';
import { newBeat, newTrack } from './model';

/** The two stories deliberately reuse a chapter slug and a scene ID. */
function fixture(tracks: Track[] = []): PlanningProps {
  const card = {
    story_id: 'book',
    chapter_id: 'ch',
    chapter_title: 'Opening',
    scene_id: 'scene',
    index: 0,
    label: 'An oath',
    version: 'v',
    state: 'written' as const,
    words: 7,
    plan: {},
  };
  const board = {
    cards: [
      card,
      { ...card, scene_id: 'future', state: 'planned' as const, index: null, label: 'The return' },
    ],
    chapters: [],
    omissions: [],
  };
  return {
    workspace: {
      project_id: 'p',
      root_path: 'path',
      project_name: 'Books',
      stories: ['book', 'next'].map((id) => ({
        project_id: 'p',
        id,
        name: id,
        logline: 'Original premise',
        kind: 'novel',
        status: 'draft',
        display_order: 1,
        timeline_anchor: null,
      })),
      documents: [],
      active_story_id: 'book',
      active_document_id: 'ch',
    },
    tabs: [],
    storyId: 'book',
    data: { tracks, overviews: [], series: [] },
    version: 'first',
    busy: false,
    board,
    boards: {
      book: board,
      next: { ...board, cards: [{ ...card, story_id: 'next', label: 'Elsewhere' }] },
    },
    save: vi.fn().mockResolvedValue(true),
    refresh: vi.fn(),
    onOpenScene: vi.fn(),
    onOpenEntry: vi.fn(),
    onOpenPlan: vi.fn(),
    onTask: vi.fn(),
    onPublish: vi.fn(),
    onOpen: vi.fn(),
    onAdvice: vi.fn(),
  };
}

/** Tests operate real controls to catch missing accessible labels and accidental submits. */
function click(name: string) {
  fireEvent.click(screen.getByRole('button', { name }));
}
/** Field changes remain local until explicit save. */
function fill(label: string, value: string) {
  fireEvent.change(screen.getByLabelText(label), { target: { value } });
}

it('keeps the premise authoritative and retains the overview draft after a rejected save', async () => {
  const props = fixture();
  vi.mocked(props.save).mockResolvedValue(false);
  render(<Studio {...props} />);
  expect(screen.getByText('Original premise')).toBeInTheDocument();
  click('Edit overview');
  fill('Stakes', 'Private alternative');
  click('Save overview');
  await waitFor(() => expect(props.save).toHaveBeenCalledTimes(1));
  expect(vi.mocked(props.save).mock.calls[0][0].overviews[0]).toEqual({
    story_id: 'book',
    themes: '',
    conflict: '',
    stakes: 'Private alternative',
    ending: '',
    alternatives: '',
  });
  expect(screen.getByLabelText('Stakes')).toHaveValue('Private alternative');
  expect(props.workspace.stories[0].logline).toBe('Original premise');
});

it('tracks a promise across saved and unwritten scenes and hands off a separate task', async () => {
  const props = fixture();
  const ui = render(<Studio {...props} />);
  click('New thread');
  fill('Thread title', 'A promise');
  fill('State', 'deliberately_open');
  click('Add beat');
  fill('Beat title', 'Setup');
  fill('Role', 'Clue');
  expect(screen.queryByRole('option', { name: /Elsewhere/ })).not.toBeInTheDocument();
  const option = screen.getByRole('option', { name: /An oath/ });
  fill('Scene', option.getAttribute('value')!);
  click('Link scene');
  click('Add beat');
  fill('Beat title', 'Payoff');
  fill('Scene', screen.getByRole('option', { name: /The return/ }).getAttribute('value')!);
  click('Link scene');
  expect(props.save).not.toHaveBeenCalled();
  click('Save thread');
  await waitFor(() => expect(props.save).toHaveBeenCalledTimes(1));
  const data = vi.mocked(props.save).mock.calls[0][0];
  const saved = data.tracks[0];
  expect(saved.state).toBe('deliberately_open');
  expect(saved.beats.map((b) => b.scenes[0].scene_id)).toEqual(['scene', 'future']);
  expect(props.data.tracks).toEqual([]);
  ui.rerender(<Studio {...props} data={data} version="second" />);
  click('Create revision task');
  expect(props.onTask).toHaveBeenCalledWith(saved);
  expect(props.onPublish).not.toHaveBeenCalled();
  expect(props.onAdvice).not.toHaveBeenCalled();
});

it('never retargets a detached link by position and follows a verified move', () => {
  const track = newTrack('book', 'thread');
  const beat = newBeat('Promise');
  beat.scenes = [{ story_id: 'book', scene_id: 'scene', chapter_id: 'old', label: 'Original' }];
  track.beats = [beat];
  track.title = 'Oath';
  track.state = 'resolved';
  const props = fixture([track]);
  props.focusId = track.id;
  const ui = render(<Studio {...props} />);
  click('Open An oath');
  expect(props.onOpenScene).toHaveBeenCalledWith(props.board.cards[0], {trackId: track.id,beatId:beat.id});
  const broken = {
    ...props.board,
    cards: [{ ...props.board.cards[0], state: 'detached' as const, index: null }],
  };
  ui.rerender(<Studio {...props} board={broken} boards={{ book: broken }} />);
  expect(screen.queryByRole('button', { name: 'Open An oath' })).not.toBeInTheDocument();
  expect(screen.getByText(/Detached/)).toBeInTheDocument();
  expect(screen.getByText('Resolved')).toBeInTheDocument();
  expect(props.save).not.toHaveBeenCalled();
});

it('copies optional framework beats into an editable draft and preserves existing work', async () => {
  const old = newTrack('book', 'plot');
  old.title = 'Original';
  const props = fixture([old]);
  render(<Studio {...props} />);
  click('New framework');
  fill('Framework title', 'Alternative');
  fill('Beat template', 'three');
  fireEvent.click(screen.getByRole('checkbox', { name: 'Act II · Confrontation' }));
  click('Add selected beats');
  fill('Beat title', 'Private new title');
  click('Save framework');
  await waitFor(() => expect(props.save).toHaveBeenCalledTimes(1));
  const data = vi.mocked(props.save).mock.calls[0][0];
  expect(data.tracks[0]).toEqual(old);
  expect(data.tracks[1].beats).toHaveLength(2);
  expect(data.tracks[1].beats.some((b) => b.title === 'Private new title')).toBe(true);
  expect(props.onPublish).not.toHaveBeenCalled();
});

/** Existing incoming dependencies block deletion. A mutual thematic connection is still valid. */
it('prevents prerequisite cycles and preserves related links when reordering', async () => {
  const a = newTrack('book', 'plot'),
    b = newTrack('book', 'plot');
  a.title = 'Main';
  b.title = 'Subplot';
  b.parent_id = a.id;
  const first = newBeat('First');
  const second = newBeat('Second');
  const third = newBeat('Third');
  a.beats = [first, second];
  b.beats = [third];
  third.requires = [first.id];
  third.related = [first.id];
  const props = fixture([a, b]);
  props.focusId = a.id;
  render(<Studio {...props} />);
  expect(screen.getByRole('button', { name: 'Delete plot' })).toBeDisabled();
  click('Edit plot');
  expect(screen.queryByRole('option', { name: 'Subplot' })).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Remove beat' })).toBeDisabled();
  fill('Other beat', third.id);
  expect(screen.getByRole('alert')).toHaveTextContent('cycle');
  expect(screen.getByRole('button', { name: 'Connect beats' })).toBeDisabled();
  fill('Connection type', 'related');
  fill('Other beat', third.id);
  click('Connect beats');
  click('Move later');
  click('Save plot');
  await waitFor(() => expect(props.save).toHaveBeenCalledTimes(1));
  expect(vi.mocked(props.save).mock.calls[0][0].tracks[0].beats).toEqual([
    second,
    { ...first, related: [third.id] },
  ]);
  expect(first.related).toEqual([]);
});

/** Replacing an unverified reference is an explicit private draft action. */
it('requires unlinking a disputed scene and qualifies replacements by their other book', async () => {
  const track = newTrack('book', 'thread');
  track.title = 'Reveal';
  const beat = newBeat('Payoff');
  beat.scenes = [{ story_id: 'book', chapter_id: 'ch', scene_id: 'scene', label: 'Old promise' }];
  track.beats = [beat];
  const props = fixture([track]);
  props.focusId = track.id;
  props.board.cards.push({ ...props.board.cards[0], chapter_id: 'copy' });
  render(<Studio {...props} />);
  expect(screen.getByText(/Ambiguous scene/)).toBeInTheDocument();
  click('Edit thread');
  expect(screen.queryByRole('option', { name: /An oath/ })).not.toBeInTheDocument();
  click('Unlink Old promise');
  fireEvent.click(screen.getByText(/Additional books/));
  fireEvent.click(screen.getByRole('checkbox', { name: 'next' }));
  fill('Scene', screen.getByRole('option', { name: /Elsewhere/ }).getAttribute('value')!);
  click('Link scene');
  expect(screen.getByRole('checkbox', { name: 'next' })).toBeDisabled();
  click('Save thread');
  await waitFor(() => expect(props.save).toHaveBeenCalledTimes(1));
  const saved = vi.mocked(props.save).mock.calls[0][0].tracks[0];
  expect(saved.story_ids).toEqual(['next']);
  expect(saved.beats[0].scenes).toEqual([
    { story_id: 'next', scene_id: 'scene', chapter_id: 'ch', label: 'Elsewhere' },
  ]);
  expect(track.beats[0].scenes[0].story_id).toBe('book');
});

it('guards shell navigation and stale character arc edits while preserving deleted references', () => {
  const arc = newTrack('book', 'arc');
  arc.title = 'A flat arc';
  arc.character_id = 'gone';
  const props = fixture([arc]);
  props.focusId = arc.id;
  props.onEditing = vi.fn();
  const ui = render(<Studio {...props} />);
  expect(screen.getByText(/Missing world entry/)).toBeInTheDocument();
  click('Edit arc');
  expect(props.onEditing).toHaveBeenLastCalledWith(true);
  expect(screen.getByLabelText('Character or group')).toHaveValue('gone');
  fill('Purpose', 'A private motivation');
  ui.rerender(<Studio {...props} version="changed" />);
  expect(screen.getByRole('button', { name: 'Save arc' })).toBeDisabled();
  expect(screen.getByLabelText('Purpose')).toHaveValue('A private motivation');
  click('Cancel');
  expect(props.onEditing).toHaveBeenLastCalledWith(false);
  expect(props.save).not.toHaveBeenCalled();
  click('Edit arc');
  ui.unmount();
  expect(props.onEditing).toHaveBeenLastCalledWith(false);
});

it('creates independent custom template copies and confirms deletion without touching scenes', async () => {
  const props = fixture();
  const ui = render(<Studio {...props} />);
  click('New framework');
  fill('Framework title', 'Custom');
  for (let i = 0; i < 2; i++) {
    fill('Beat template', 'custom');
    fill('One beat per line', 'Rise\nFall');
    click('Add selected beats');
  }
  click('Save framework');
  await waitFor(() => expect(props.save).toHaveBeenCalledTimes(1));
  const data = vi.mocked(props.save).mock.calls[0][0];
  expect(new Set(data.tracks[0].beats.map((b) => b.id)).size).toBe(4);
  ui.rerender(<Studio {...props} data={data} version="updated" />);
  click('Delete framework');
  expect(props.save).toHaveBeenCalledTimes(1);
  click('Confirm deletion');
  await waitFor(() => expect(props.save).toHaveBeenCalledTimes(2));
  expect(vi.mocked(props.save).mock.calls[1][0]).toEqual(props.data);
  expect(props.onPublish).not.toHaveBeenCalled();
});

/** A bounded chooser keeps repeated captions and a distant unwritten scene accessible. */
it('pages past identical scene captions without ever offering a dirty or anonymous source', async () => {
  const props = fixture();
  const first = props.board.cards[0];
  props.board.cards = [
    { ...first, scene_id: null, label: 'Untracked' },
    { ...first, chapter_id: 'dirty', label: 'Dirty' },
    ...Array.from({ length: 81 }, (_, i) => ({
      ...first,
      index: i,
      scene_id: 'stable-' + i,
      label: 'Repeating',
    })),
  ];
  props.tabs = [
    {
      kind: 'manuscript',
      storyId: 'book',
      documentId: 'dirty',
      dirty: true,
      diskVersion: 'v',
    } as PlanningProps['tabs'][number],
  ];
  render(<Studio {...props} />);
  click('New plot');
  fill('Plot title', 'Opening');
  click('Add beat');
  fill('Beat title', 'Final scene');
  expect(screen.queryByRole('option', { name: /Dirty|Untracked/ })).not.toBeInTheDocument();
  expect(screen.getAllByRole('option', { name: /Repeating/ })).toHaveLength(80);
  click('Next scenes');
  fill('Scene', screen.getByRole('option', { name: /Repeating/ }).getAttribute('value')!);
  click('Link scene');
  click('Save plot');
  await waitFor(() => expect(props.save).toHaveBeenCalledTimes(1));
  expect(vi.mocked(props.save).mock.calls[0][0].tracks[0].beats[0].scenes[0].scene_id).toBe(
    'stable-80',
  );
});
