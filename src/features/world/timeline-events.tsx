/**
 * Renders the Timeline events interface for the world feature. Components here translate props
 * and store state into author-facing controls.
 */
import type { CalendarConfiguration } from './calendar-configuration.types';
import { formatCalendarYear, normalizeCalendarConfiguration } from './calendar-configuration.store';
import type { TimelineEventRecord } from './timeline-events.types';
import { sortTimelineEvents } from './timeline-events.store';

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
      {sortedEvents.length === 0 ? (
        <p>No timeline events yet.</p>
      ) : (
        <ol>
          {sortedEvents.map((event) => (
            <li key={event.id}>
              <strong>{event.title}</strong>
              {event.year != null ? ` · ${formatCalendarYear(event.year, normalizedCalendar)}` : ''}
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}
