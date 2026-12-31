/**
 * Defines TypeScript contracts for Timeline events. These shapes mirror backend responses,
 * project files, or shared UI state used by the world code.
 */
import type { ProjectWorkspace, WorkspaceTimelineEvent } from '../workspace/projectWorkspace.types';
import type { EvidenceAnchor } from '../search/story-memory.types';

/**
 * Names the Timeline Event Record contract so related code can share one typed shape.
 */
export type TimelineEventRecord = WorkspaceTimelineEvent;

/**
 * Describes the Timeline Event Draft shape used by the Timeline events workflow.
 */
export interface TimelineEventDraft {
  id?: string;
  title: string;
  description: string;
  date_mode: 'exact' | 'approximate' | 'relative' | 'unknown' | string;
  year: number | null;
  time_order?: number | null;
  relative_to_event_id?: string | null;
  tags: string[];
}

/**
 * Describes the Timeline Events Result shape used by the Timeline events workflow.
 */
export interface TimelineEventsResult {
  diagnostics?: string[];
  events: TimelineEventRecord[];
  workspace: ProjectWorkspace;
}

/** Identity captured when the project opened. Never infer it from the current folder. */
export interface TimelineOwner {
  project_path: string;
  project_id: string;
  resolved_root: string;
}

/** Author-facing deletion consequences plus the version of the reviewed dependency set. */
export interface TimelineRemovalImpact {
  references: string[];
  blockers: string[];
  impact_version: string;
}

/** Calendar labels are already adapted to the shell. Source navigation rechecks saved evidence. */
export interface TimelineModeProps {
  workspace?: ProjectWorkspace | null;
  viewYear: number;
  setViewYear: (year: number) => void;
  calendar?: { eraName: string; yearPrefix: string; yearSuffix: string; presentYear: number };
  stories?: ProjectWorkspace['stories'];
  events?: TimelineEventRecord[];
  focusAnchor?: EvidenceAnchor | null;
  onOpenCitation?: ((anchor: EvidenceAnchor) => Promise<boolean | undefined>) | null;
  onCreateEvent?: ((draft: TimelineEventDraft) => Promise<unknown>) | null;
  onUpdateEvent?:
    | ((event: TimelineEventRecord, original: TimelineEventRecord) => Promise<unknown>)
    | null;
  onDeleteEvent?: ((event: TimelineEventRecord, version: string) => Promise<unknown>) | null;
  onPreviewEventRemoval?: ((event: TimelineEventRecord) => Promise<TimelineRemovalImpact>) | null;
  onRefreshEvents?: (() => Promise<unknown>) | null;
}
