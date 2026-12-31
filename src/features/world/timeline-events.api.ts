/**
 * Wraps Tauri command calls for Timeline events. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type {
  TimelineEventDraft,
  TimelineEventRecord,
  TimelineEventsResult,
  TimelineOwner,
  TimelineRemovalImpact,
} from './timeline-events.types';

/**
 * Performs the list Timeline Events operation used by the Timeline events workflow.
 */
export function listTimelineEvents(owner: TimelineOwner): Promise<TimelineEventsResult> {
  return invokeCommand<TimelineEventsResult>('list_timeline_events', {
    request: owner,
  });
}

/**
 * Performs the create Timeline Event operation used by the Timeline events workflow.
 */
export function createTimelineEvent(
  owner: TimelineOwner,
  event: TimelineEventDraft,
): Promise<TimelineEventsResult> {
  return invokeCommand<TimelineEventsResult>('create_timeline_event', {
    request: {
      ...owner,
      title: event.title,
      description: event.description,
      date_mode: event.date_mode,
      year: event.year,
      ...(event.time_order != null ? { time_order: event.time_order } : {}),
      relative_to_event_id: event.relative_to_event_id ?? null,
      tags: event.tags,
    },
  });
}

/**
 * Performs the update Timeline Event operation used by the Timeline events workflow.
 */
export function updateTimelineEvent(
  owner: TimelineOwner,
  event: TimelineEventRecord,
  reviewedEvent: TimelineEventRecord,
): Promise<TimelineEventsResult> {
  return invokeCommand<TimelineEventsResult>('update_timeline_event', {
    request: { ...owner, event, reviewed_event: reviewedEvent },
  });
}

/** Examine persisted dependencies without approving the deletion. */
export function previewTimelineEventRemoval(
  owner: TimelineOwner,
  reviewedEvent: TimelineEventRecord,
): Promise<TimelineRemovalImpact> {
  return invokeCommand<TimelineRemovalImpact>('preview_timeline_event_removal', {
    request: { ...owner, reviewed_event: reviewedEvent },
  });
}

/** Confirm the exact reference set shown to the author, even when no uses were found. */
export function deleteTimelineEvent(
  owner: TimelineOwner,
  reviewedEvent: TimelineEventRecord,
  impactVersion: string,
): Promise<TimelineEventsResult> {
  return invokeCommand<TimelineEventsResult>('delete_timeline_event', {
    request: { ...owner, reviewed_event: reviewedEvent, impact_version: impactVersion },
  });
}
