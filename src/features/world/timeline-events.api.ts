/**
 * Wraps Tauri command calls for Timeline events. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type {
  TimelineEventDraft,
  TimelineEventRecord,
  TimelineEventsResult,
} from './timeline-events.types';

/**
 * Performs the list Timeline Events operation used by the Timeline events workflow.
 */
export function listTimelineEvents(projectPath: string): Promise<TimelineEventsResult> {
  return invokeCommand<TimelineEventsResult>('list_timeline_events', {
    request: { project_path: projectPath },
  });
}

/**
 * Performs the create Timeline Event operation used by the Timeline events workflow.
 */
export function createTimelineEvent(
  projectPath: string,
  event: TimelineEventDraft,
): Promise<TimelineEventsResult> {
  return invokeCommand<TimelineEventsResult>('create_timeline_event', {
    request: {
      project_path: projectPath,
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
  projectPath: string,
  event: TimelineEventRecord,
): Promise<TimelineEventsResult> {
  return invokeCommand<TimelineEventsResult>('update_timeline_event', {
    request: { project_path: projectPath, event },
  });
}

/**
 * Performs the delete Timeline Event operation used by the Timeline events workflow.
 */
export function deleteTimelineEvent(
  projectPath: string,
  eventId: string,
): Promise<TimelineEventsResult> {
  return invokeCommand<TimelineEventsResult>('delete_timeline_event', {
    request: { project_path: projectPath, event_id: eventId },
  });
}
