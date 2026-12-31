/** Derive independent reading and world orders from one saved snapshot without changing its cards. */
import { sceneOrder, sceneYear } from '../../editor/scene-time';
import type { WorkspaceTimelineEvent } from '../../workspace/projectWorkspace.types';
import type { Card } from '../types';

/** An event index is unique to one qualified project. Never guess from a repeated title. */
export function sceneMoment(card: Card, events: Map<string, WorkspaceTimelineEvent>) {
  const event = card.plan.event ? events.get(card.plan.event) : undefined;
  const source = event ? [event] : [];
  const year = sceneYear(card.plan, source);
  const order = sceneOrder(card.plan, source);
  const caption =
    year == null
      ? card.plan.event
        ? 'Unresolved event'
        : 'Date unknown'
      : 'Year ' +
        year +
        (order == null ? ' · order unknown' : ' · order ' + order) +
        (event && order != null && card.plan.time_order == null ? ' (inherited)' : '');
  return { year, order, caption };
}

/** Undated scenes follow dated groups. An unknown order within a year is not evidence of a tie. */
export function sequences(cards: Card[], events: Map<string, WorkspaceTimelineEvent>) {
  const counts = new Map<string, number>();
  const reading = cards.map((card, ordinal) => {
    const moment = sceneMoment(card, events);
    const key =
      moment.order == null || card.index == null
        ? null
        : JSON.stringify([moment.year, moment.order]);
    if (key) counts.set(key, (counts.get(key) ?? 0) + 1);
    return { card, ordinal, ...moment, key };
  });
  const world = reading
    .filter((row) => row.card.index != null)
    .sort(
      (a, b) =>
        (a.year ?? Infinity) - (b.year ?? Infinity) ||
        (a.order ?? Infinity) - (b.order ?? Infinity) ||
        a.ordinal - b.ordinal,
    );
  return { reading, world, counts };
}

/** UI rows retain only references to the original saved cards. */
export type Row = ReturnType<typeof sequences>['reading'][number];
