/** Verify publication-order editing and reader mode without provider calls or project files. */
import { afterEach, expect, it, vi } from 'vitest';
import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { invokeCommand } from '../../../shared/api/tauriClient';
import { SeriesPlanner } from './index';
import { fixtures } from './series-fixtures';
import type { PlanningProps } from '../types';
vi.mock('../../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const bridge = vi.mocked(invokeCommand);
afterEach(() => vi.resetAllMocks());

/** A real reader must not fetch raw chapter text, even as a fallback. */
function serve(props: PlanningProps, version = 'v1') {
  bridge.mockImplementation(async (name, args) => {
    if (name === 'read_planning') return { version: props.version, data: props.data };
    if (name === 'read_storyboard') return props.boards[String(args?.story)];
    if (name === 'read_world_entry')
      return {
        entry: props.workspace.world_entries![0],
        workspace: props.workspace,
        disk_version: version,
        facts: [{ id: 'fact', status: 'accepted', value: 'SECRET', predicate: 'PRIVATE' }],
        assessments: [{ classification: 'accepted', eligible: true }],
      };
    throw new Error('Unexpected bare search.');
  });
}
const click = (name: string) => fireEvent.click(screen.getByRole('button', { name }));
const select = (name: string, value: string) =>
  fireEvent.change(screen.getByRole('combobox', { name }), { target: { value } });

it('creates a private series, reorders without changing story dates and requires a separate save', async () => {
  const props = fixtures();
  props.data.series = [];
  const save = vi.fn<PlanningProps['save']>(async () => true),
    onEditing = vi.fn();
  render(<SeriesPlanner {...props} save={save} onEditing={onEditing} />);
  click('New series');
  expect(onEditing).toHaveBeenLastCalledWith(true);
  fireEvent.change(screen.getByLabelText('Series title'), { target: { value: 'Private trilogy' } });
  select('Book to add', 'prequel');
  click('Add book');
  click('Move book 2 earlier');
  click('Review series');
  expect(save).not.toHaveBeenCalled();
  click('Save series');
  await waitFor(() => expect(onEditing).toHaveBeenLastCalledWith(false));
  expect(save.mock.calls[0][0].series[0]).toMatchObject({
    story_ids: ['prequel', 'first'],
    title: 'Private trilogy',
    disclosures: [],
  });
  expect(props.data.series).toEqual([]);
  expect(props.boards.prequel.cards[0].plan.year).toBe(400);
});

it('shows a shared thread, prevents destructive removal and preserves a failed author draft', async () => {
  const props = fixtures();
  props.data.tracks.push({
    id: 'thread',
    title: 'PRIVATE shared thread',
    kind: 'thread',
    story_id: 'first',
    story_ids: ['prequel'],
    state: 'open',
    intent: '',
    character_id: null,
    parent_id: null,
    beats: [],
  });
  const save = vi.fn<PlanningProps['save']>(async () => false),
    onOpenPlan = vi.fn();
  render(<SeriesPlanner {...props} save={save} onOpenPlan={onOpenPlan} />);
  click('Open plan');
  expect(onOpenPlan).toHaveBeenCalledWith('thread');
  click('Edit series');
  expect(screen.getByRole('button', { name: 'Remove book 1' })).toBeDisabled();
  fireEvent.change(screen.getByLabelText('Series title'), { target: { value: 'Changed' } });
  click('Review series');
  click('Save series');
  await screen.findByRole('alert');
  click('Back to editing');
  expect(screen.getByLabelText('Series title')).toHaveValue('Changed');
  click('Cancel series draft');
  click('Delete series');
  click('Cancel deletion');
  expect(save).toHaveBeenCalledTimes(1);
  click('Delete series');
  click('Confirm delete series');
  await screen.findByRole('alert');
  expect(save.mock.calls[1][0]).toEqual({ ...props.data, series: [] });
});

it('links a fact without copying its value and saves only the entered reader wording', async () => {
  const props = fixtures();
  serve(props);
  const save = vi.fn<PlanningProps['save']>(async () => true);
  render(<SeriesPlanner {...props} save={save} />);
  click('Edit series');
  click('Add release');
  select('Release scene', '0');
  select('Supporting entry (optional)', 'entry');
  await screen.findByRole('option', { name: /SECRET.*fact/ });
  select('Accepted fact', 'fact');
  expect(screen.getByLabelText('Reader-visible text')).toHaveValue('');
  expect(screen.getByRole('button', { name: 'Keep in series draft' })).toBeDisabled();
  fireEvent.change(screen.getByLabelText('Reader-visible text'), {
    target: { value: 'Public wording only' },
  });
  click('Keep in series draft');
  expect(save).not.toHaveBeenCalled();
  click('Review series');
  click('Save series');
  await waitFor(() => expect(save).toHaveBeenCalledTimes(1));
  expect(save.mock.calls[0][0].series[0].disclosures[2]).toMatchObject({
    text: 'Public wording only',
    entry_id: 'entry',
    fact_id: 'fact',
    at: { story_id: 'first', chapter_id: 'same', scene_id: 'first-scene' },
  });
});

it('reveals only selected releases, excludes hidden search counts, and invalidates pending advice on cutoff change', async () => {
  const props = fixtures();
  serve(props);
  const onAdvice = vi.fn<PlanningProps['onAdvice']>(),
    onReaderMode = vi.fn();
  const view = render(<SeriesPlanner {...props} onAdvice={onAdvice} onReaderMode={onReaderMode} />);
  click('Reader view');
  expect(onReaderMode).toHaveBeenLastCalledWith(true);
  expect(view.container.innerHTML).not.toMatch(/PRIVATE|SECRET|TWIST/);
  select('Read through scene', '0');
  click('Show releases');
  await screen.findByText('Public clue');
  expect(screen.getByRole('status')).toHaveTextContent('1 result');
  expect(view.container.innerHTML).not.toMatch(/PRIVATE|SECRET|TWIST/);
  expect(onAdvice).not.toHaveBeenCalled();
  click('Review advice');
  await waitFor(() => expect(onAdvice).toHaveBeenCalledTimes(1));
  const [text, recheck] = onAdvice.mock.calls[0];
  expect(text).toBe('Public clue');
  expect(await recheck()).toBe(true);
  select('Book', '1');
  expect(screen.queryByText('Public clue')).toBeNull();
  expect(await recheck()).toBe(false);
  select('Read through scene', '0');
  click('Show releases');
  await screen.findByText('TWIST');
  expect(view.container.innerHTML).not.toMatch(/PRIVATE|SECRET/);
  select('Book', '0');
  select('Read through scene', '0');
  fireEvent.change(screen.getByRole('searchbox'), { target: { value: 'twist' } });
  click('Search releases');
  await screen.findByText(/0 results/);
  expect(screen.queryByText('TWIST')).toBeNull();
  click('Back to author view');
  expect(onReaderMode).toHaveBeenLastCalledWith(false);
});

it('rejects failed approval checks and never exposes a native error containing hidden text', async () => {
  const props = fixtures();
  serve(props);
  const onAdvice = vi.fn<PlanningProps['onAdvice']>();
  render(<SeriesPlanner {...props} onAdvice={onAdvice} />);
  click('Reader view');
  select('Book', '1');
  select('Read through scene', '0');
  click('Show releases');
  const quote = await screen.findByText('TWIST');
  fireEvent.click(within(quote.closest('article')!).getByRole('button', { name: 'Review advice' }));
  await waitFor(() => expect(onAdvice).toHaveBeenCalledTimes(1));
  bridge.mockRejectedValueOnce(new Error('PRIVATE SECRET'));
  await act(async () => {
    expect(await onAdvice.mock.calls[0][1]()).toBe(false);
  });
  expect(screen.getByRole('alert')).not.toHaveTextContent(/PRIVATE|SECRET/);
  expect(screen.queryByText('TWIST')).toBeNull();
});

it('cancels late results and clears a displayed projection as soon as the saved order changes', async () => {
  const props = fixtures();
  let finish!: (value: unknown) => void;
  bridge.mockReturnValueOnce(
    new Promise((resolve) => {
      finish = resolve;
    }),
  );
  const view = render(<SeriesPlanner {...props} />);
  click('Reader view');
  select('Read through scene', '0');
  click('Show releases');
  click('Cancel check');
  await act(async () => finish({ version: props.version, data: props.data }));
  expect(screen.queryByText('Public clue')).toBeNull();
  serve(props);
  click('Show releases');
  await screen.findByText('Public clue');
  view.rerender(<SeriesPlanner {...props} version="v2" />);
  expect(screen.queryByText('Public clue')).toBeNull();
  expect(screen.getByRole('alert')).toHaveTextContent(/changed/);
});
it('revokes the advice callback permanently when a linked fact version changes', async () => {
  const props = fixtures();
  serve(props);
  const onAdvice = vi.fn<PlanningProps['onAdvice']>();
  render(<SeriesPlanner {...props} onAdvice={onAdvice} />);
  click('Reader view');
  select('Book', '1');
  select('Read through scene', '0');
  click('Show releases');
  const quote = await screen.findByText('TWIST');
  fireEvent.click(within(quote.closest('article')!).getByRole('button', { name: 'Review advice' }));
  await waitFor(() => expect(onAdvice).toHaveBeenCalledTimes(1));
  const check = onAdvice.mock.calls[0][1];
  serve(props, 'v2');
  await act(async () => {
    expect(await check()).toBe(false);
  });
  serve(props);
  expect(await check()).toBe(false);
  expect(screen.queryByText('TWIST')).toBeNull();
});
