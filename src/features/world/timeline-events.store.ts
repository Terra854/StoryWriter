/**
 * Owns client-side state transitions for Timeline events. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { TimelineEventDraft, TimelineEventRecord } from './timeline-events.types';

/**
 * Performs the sort Timeline Events operation used by the Timeline events workflow.
 */
export function sortTimelineEvents<
  T extends { year: number | null; title: string; time_order?: number | null },
>(events: T[]): T[] {
  return [...events].sort((left, right) => {
    const leftYear = left.year ?? Number.MAX_SAFE_INTEGER;
    const rightYear = right.year ?? Number.MAX_SAFE_INTEGER;
    if (leftYear !== rightYear) return leftYear - rightYear;
    // Unknown order is a separate display group. Do not turn display position into time.
    const order = (left.time_order ?? Infinity) - (right.time_order ?? Infinity);
    return order || left.title.localeCompare(right.title);
  });
}

/**
 * Performs the event To Draft operation used by the Timeline events workflow.
 */
export function eventToDraft(event: TimelineEventRecord): TimelineEventDraft {
  return {
    id: event.id,
    title: event.title,
    description: event.description,
    date_mode: event.date_mode || 'exact',
    year: event.year,
    time_order: event.time_order ?? null,
    relative_to_event_id: event.relative_to_event_id ?? null,
    tags: event.tags ?? [],
  };
}

/**
 * Performs the normalize Timeline Event Draft operation used by the Timeline events workflow.
 */
export function normalizeTimelineEventDraft(draft: TimelineEventDraft): TimelineEventDraft {
  return {
    ...draft,
    title: draft.title.trim(),
    description: draft.description.trim(),
    date_mode: draft.date_mode || 'exact',
    year: draft.year == null || Number.isNaN(Number(draft.year)) ? null : Number(draft.year),
    time_order:
      (draft.date_mode || 'exact') === 'exact' && draft.year != null
        ? (draft.time_order ?? null)
        : null,
    relative_to_event_id: draft.relative_to_event_id?.trim() || null,
    tags: [...new Set((draft.tags ?? []).map((tag) => tag.trim()).filter(Boolean))],
  };
}
