/** Resolve authored dates independently of narrative order and the browsing year. */
import { validOrder } from '../world/chronology';

type EventDate = {
  id: string;
  title: string;
  year: number | null;
  date_mode: string;
  time_order?: number | null;
  relative_to_event_id?: string | null;
};
/** A relative reference uses a stable timeline ID. Unknown time stays unknown. */
export interface SceneDate {
  year?: number | null;
  event?: string | null;
  offset?: number;
  time_order?: number | null;
}

/** Match Rust's complete signed-year range, rejecting overflow rather than rounding it. */
function year(value?: number | null) {
  return typeof value === 'number' &&
    Number.isInteger(value) &&
    value >= -2147483648 &&
    value <= 2147483647
    ? value
    : null;
}

/** Only one exact event can supply an authoritative cutoff. */
export function sceneYear(date: SceneDate, events: EventDate[] = []) {
  if (date.event == null) return year(date.year);
  if (!date.event.trim() || date.year != null || year(date.offset ?? 0) === null) return null;
  const matches = events.filter((e) => e.id === date.event);
  const event = matches[0];
  return matches.length === 1 &&
    event.date_mode === 'exact' &&
    year(event.year) !== null &&
    event.relative_to_event_id == null &&
    validOrder(event.time_order)
    ? year(event.year! + (date.offset ?? 0))
    : null;
}

/** Explicit scene order, including zero, takes precedence over an exact event's
 * position. A signed year offset changes the year only. */
export function sceneOrder(date: SceneDate, events: EventDate[] = []) {
  if (sceneYear(date, events) === null) return null;
  return (
    date.time_order ??
    (date.event ? events.find((event) => event.id === date.event)?.time_order : null) ??
    null
  );
}

/** Read older label-based anchors without guessing when labels collide or an event disappears. */
export function storyAnchorYear(
  story: { timeline_anchor?: string | null } | null,
  events: EventDate[] = [],
) {
  const value = story?.timeline_anchor ?? '';
  const exact = /^exact:(-?\d+)$/.exec(value);
  if (exact) return year(Number(exact[1]));
  const relative = /^(event|relative):(.+):(-?\d+)$/.exec(value);
  if (!relative) return null;
  const candidates = events.filter(
    (e) => (relative[1] === 'event' ? e.id : e.title) === relative[2],
  );
  return candidates.length === 1
    ? sceneYear({ event: candidates[0].id, offset: Number(relative[3]) }, events)
    : null;
}

/** An imported or duplicated reference is visible for repair but cannot select an owner. */
export function ownedSceneReferences<T extends { id: string; project_id: string }>(
  rows: T[] | undefined,
  project: string,
): T[] {
  const counts = new Map<string, number>();
  for (const { id } of rows ?? []) counts.set(id, (counts.get(id) ?? 0) + 1);
  return (rows ?? []).filter((row) => row.project_id === project && counts.get(row.id) === 1);
}
