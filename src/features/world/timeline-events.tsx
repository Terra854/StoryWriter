/**
 * Renders the Timeline events interface for the world feature. Components here translate props
 * and store state into author-facing controls.
 */
import { validOrder } from './chronology';
import type { CalendarConfiguration } from './calendar-configuration.types';
import { formatCalendarYear, normalizeCalendarConfiguration } from './calendar-configuration.store';
import type { TimelineEventRecord } from './timeline-events.types';
import { sortTimelineEvents } from './timeline-events.store';

/** Identify unresolved legacy chains without deleting them or assigning an inferred date. */
export function TimelineDiagnostics({ events }: { events: TimelineEventRecord[] }) {
  const owners = new Map(events.map((event) => [event.id, event]));
  const problems = new Set<string>();
  for (const event of events) {
    const seen = new Set<string>();
    let current: TimelineEventRecord | undefined = event;
    if (!event.id || owners.get(event.id) !== event)
      problems.add('Duplicate or missing event identity.');
    if (
      event.time_order != null &&
      (!validOrder(event.time_order) || event.year == null || event.date_mode !== 'exact')
    )
      problems.add('Invalid order within the year for ' + event.title + '.');
    if (event.date_mode === 'exact' && event.year == null)
      problems.add('Missing year for ' + event.title + '.');
    if (!['exact', 'relative', 'approximate', 'unknown'].includes(event.date_mode))
      problems.add('Unknown date mode for ' + event.title + '.');
    while (current?.date_mode === 'relative') {
      if (seen.has(current.id)) {
        problems.add('Timeline cycle involving ' + current.title + '.');
        break;
      }
      seen.add(current.id);
      current = owners.get(current.relative_to_event_id ?? '');
      if (!current) problems.add('Missing timeline dependency for ' + event.title + '.');
    }
  }
  if (!problems.size) return null;
  return (
    <div role="alert" className="world-entry-error">
      {Array.from(problems).join(' ')} Review these events before editing the timeline.
    </div>
  );
}

/**
 * Renders or coordinates Timeline Events View for the Timeline events UI flow.
 */
export function TimelineEventsView({
  events,
  calendar,
}: {
  events: TimelineEventRecord[];
  calendar: Partial<CalendarConfiguration> | null | undefined;
}) {
  const normalizedCalendar = normalizeCalendarConfiguration(calendar);
  const sortedEvents = sortTimelineEvents(events);
  return (
    <section aria-label="Timeline events">
      <h2>Timeline</h2>
      <TimelineDiagnostics events={events} />
      {sortedEvents.length === 0 ? (
        <p>No timeline events yet.</p>
      ) : (
        <ol>
          {sortedEvents.map((event) => (
            <li key={event.id}>
              <strong>{event.title}</strong>
              {event.year != null ? ` · ${formatCalendarYear(event.year, normalizedCalendar)}` : ''}
              {event.time_order != null && ' · order ' + event.time_order}
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}
