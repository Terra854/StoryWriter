/**
 * Renders the side-panel surface for Timeline events. The panel presents derived project state
 * while persistence continues through feature APIs.
 */
import type { TimelineEventRecord } from './timeline-events.types';
import { sortTimelineEvents } from './timeline-events.store';

/**
 * Renders or coordinates Timeline Events Panel for the Timeline events UI flow.
 */
export function TimelineEventsPanel({ events }: { events: TimelineEventRecord[] }) {
  return <span>{sortTimelineEvents(events).length}</span>;
}
