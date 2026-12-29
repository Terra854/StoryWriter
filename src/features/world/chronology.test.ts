/** Timeline order is authored, independent of rendering order or a chapter's position. */
import { expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import {
  sortTimelineEvents,
  normalizeTimelineEventDraft,
  eventToDraft,
} from './timeline-events.store';
import { createTimelineEvent, updateTimelineEvent } from './timeline-events.api';
import { normalizeWorldEntryDraft } from './edit-world-entries.store';
import { splitWorldFactsForYear } from './time-aware-world-state.store';
import { validOrder } from './chronology';
vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));

it('orders tied and unknown events for display without inventing a date', () => {
  const events = [
    { year: 5, title: 'Unordered' },
    { year: 5, time_order: 2, title: 'Late' },
    { year: 5, time_order: 0, title: 'B' },
    { year: 5, time_order: 0, title: 'A' },
    { year: null, title: 'Unknown' },
    { year: -5, title: 'Early' },
  ];
  expect(sortTimelineEvents(events).map((e) => e.title)).toEqual([
    'Early',
    'A',
    'B',
    'Late',
    'Unordered',
    'Unknown',
  ]);
  expect(events[0].time_order).toBeUndefined();
  expect([null, 0, 2147483647].every(validOrder)).toBe(true);
  expect([-1, 0.5, 2147483648, NaN].some(validOrder)).toBe(false);
});
it('passes order zero to creation and clears order on uncertain event dates', async () => {
  const event = {
    id: 'event',
    project_id: 'p',
    date_mode: 'exact',
    title: 'Event',
    year: 5,
    time_order: 0,
    description: '',
    tags: [],
    created_at: '',
    updated_at: '',
  };
  const draft = normalizeTimelineEventDraft(eventToDraft(event));
  await createTimelineEvent('p', draft);
  expect(invokeCommand).toHaveBeenLastCalledWith('create_timeline_event', {
    request: expect.objectContaining({ year: 5, time_order: 0 }),
  });
  const uncertain = normalizeTimelineEventDraft({ ...draft, date_mode: 'approximate' });
  expect(uncertain.time_order).toBeNull();
  await updateTimelineEvent('p', { ...event, time_order: null });
  expect(invokeCommand).toHaveBeenLastCalledWith('update_timeline_event', {
    request: expect.objectContaining({ event: expect.objectContaining({ time_order: null }) }),
  });
});
it('preserves timing when notes change and distinguishes disjoint intervals from disputes', () => {
  const facts = [
    {
      id: 'a',
      predicate: 'signal',
      value: 'Blue',
      valid_from: 5,
      valid_from_order: 0,
      valid_to: 5,
      valid_to_order: 1,
    },
    { id: 'b', predicate: 'signal', value: 'Red', valid_from: 5, valid_from_order: 2 },
  ];
  const draft = normalizeWorldEntryDraft({
    categoryId: 'c',
    name: 'N',
    aliases: [],
    notes: 'New',
    summary: '',
    status: 'draft',
    facts,
  });
  expect(draft.facts[0]).toMatchObject(facts[0]);
  expect(splitWorldFactsForYear(draft.facts, 5).contextFacts).toHaveLength(2);
  expect(
    splitWorldFactsForYear([facts[0], { ...facts[1], valid_from_order: 1 }], 5).contextFacts,
  ).toHaveLength(0);
});
