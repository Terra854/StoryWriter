/** Synthetic books share internal chapter IDs. Reader permissions never follow dates or private text. */
import { afterEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../../shared/api/tauriClient';
import type { BoardData, PlanningProps, Series } from '../types';
import { readerChoices, releasedRows, verifyReader } from './reader';
import { fixtures } from './series-fixtures';
vi.mock('../../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const bridge = vi.mocked(invokeCommand);
afterEach(() => vi.resetAllMocks());

it('uses reading order for a prequel, excludes unreleased facts and never projects chapter or scene labels', () => {
  const props = fixtures();
  const series = props.data.series[0];
  const catalog = readerChoices(props, series);
  const first = releasedRows(series, catalog, 0);
  expect(first.map((r) => r.text)).toEqual(['Public clue']);
  expect(JSON.stringify(first)).not.toMatch(/PRIVATE|TWIST|SECRET/);
  expect(releasedRows(series, catalog, 1).map((r) => r.text)).toEqual(['Public clue', 'TWIST']);
  const reverse = { ...series, story_ids: ['prequel', 'first'] };
  expect(releasedRows(reverse, readerChoices(props, reverse), 0).map((r) => r.text)).toEqual([
    'TWIST',
  ]);
});

it('blocks omitted, dirty, ambiguous, moved and detached targets instead of reusing an index', () => {
  for (const breakIt of [
    (b: BoardData) => b.omissions.push('Missing chapter'),
    (b: BoardData) => b.cards.push({ ...b.cards[0], index: 1 }),
    (b: BoardData) => {
      b.cards[0].state = 'detached';
    },
    (b: BoardData) => {
      b.cards[0].scene_id = 'new-id';
    },
    (b: BoardData) => {
      b.chapters[0].id = 'moved';
      b.cards[0].chapter_id = 'moved';
    },
  ]) {
    const props = fixtures();
    breakIt(props.boards.first);
    const choice = readerChoices(props, props.data.series[0]);
    expect(choice.blocked).toBe(true);
    expect(releasedRows(props.data.series[0], choice, 0)).toEqual([]);
  }
  const props = fixtures();
  props.tabs = [
    { kind: 'manuscript', storyId: 'first', documentId: 'same', dirty: true },
  ] as PlanningProps['tabs'];
  expect(readerChoices(props, props.data.series[0]).blocked).toBe(true);
});

it('rechecks the exact planning and board generations and only reads eligible linked facts', async () => {
  const props = fixtures(),
    series = props.data.series[0];
  const reply = (command: string, args?: Record<string, unknown>) => {
    if (command === 'read_planning') return { version: props.version, data: props.data };
    if (command === 'read_storyboard') return props.boards[String(args?.story)];
    throw new Error('Do not read a hidden fact.');
  };
  bridge.mockImplementation(async (c, args) => reply(c, args));
  const snapshot = await verifyReader(props, series, 0);
  expect(snapshot.rows.map((row) => row.text)).toEqual(['Public clue']);
  expect(bridge.mock.calls.some(([c]) => c === 'read_world_entry')).toBe(false);
  bridge.mockImplementation(async (c, args) =>
    c === 'read_storyboard'
      ? { ...props.boards.first, chapters: [{ id: 'same', version: 'changed' }] }
      : reply(c, args),
  );
  await expect(verifyReader(props, series, 0)).rejects.toThrow();
  bridge.mockImplementation(async (c, args) =>
    c === 'read_planning' ? { version: 'v-next', data: props.data } : reply(c, args),
  );
  await expect(verifyReader(props, series, 0)).rejects.toThrow();
});

it('a linked fact must be uniquely current and eligible, never adding its private wording', async () => {
  const props = fixtures(),
    series: Series = props.data.series[0];
  const fact = { id: 'fact', status: 'accepted', predicate: 'PRIVATE', value: 'SECRET' };
  const result = {
    workspace: props.workspace,
    entry: props.workspace.world_entries![0],
    facts: [fact],
    disk_version: 'fact-version',
    assessments: [{ eligible: true, classification: 'accepted' }],
  };
  bridge.mockImplementation(async (c, args) =>
    c === 'read_planning'
      ? { version: props.version, data: props.data }
      : c === 'read_storyboard'
        ? props.boards[String(args?.story)]
        : result,
  );
  const snapshot = await verifyReader(props, series, 1);
  expect(JSON.stringify(snapshot.rows)).not.toMatch(/PRIVATE|SECRET/);
  expect(snapshot.rows.map((row) => row.text)).toContain('TWIST');
  result.assessments[0].eligible = false;
  await expect(verifyReader(props, series, 1)).rejects.toThrow();
  result.assessments[0].eligible = true;
  result.facts.push(fact);
  await expect(verifyReader(props, series, 1)).rejects.toThrow();
});
it('withholds the next scene in the same chapter and refuses an older clean tab baseline', () => {
  const props = fixtures(),
    series = props.data.series[0];
  const later = { ...props.boards.first.cards[0], index: 1, scene_id: 'later' };
  props.boards.first.cards.push(later);
  series.disclosures.push({
    id: 'later-fact',
    at: { story_id: 'first', chapter_id: 'same', scene_id: 'later', label: 'PRIVATE' },
    text: 'SECRET in this chapter',
    entry_id: null,
    fact_id: null,
  });
  const catalog = readerChoices(props, series);
  expect(releasedRows(series, catalog, 0).map((r) => r.text)).toEqual(['Public clue']);
  expect(releasedRows(series, catalog, 1).map((r) => r.text)).toEqual([
    'Public clue',
    'SECRET in this chapter',
  ]);
  props.tabs = [
    {
      kind: 'manuscript',
      storyId: 'first',
      documentId: 'same',
      dirty: false,
      diskVersion: 'older',
    },
  ] as PlanningProps['tabs'];
  expect(readerChoices(props, series).blocked).toBe(true);
});
