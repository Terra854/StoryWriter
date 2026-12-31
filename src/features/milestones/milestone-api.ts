/** Local, saved-story milestones. The renderer can request a checkpoint or inspect one chapter. */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';

/** Both project identifiers travel with every command, including each recheck. */
export interface MilestoneOwner {
  project_path: string;
  resolved_root: string;
  project_id: string;
  story_id: string;
}

/** The list and comparison intentionally omit prose. */
export interface MilestoneSummary {
  id: string;
  name: string;
  created_at: string;
  story_name: string;
  chapter_count: number;
  word_count: number;
}

/** Reordering compares the relative positions of chapters shared by both versions. */
export interface ChapterChange {
  id: string;
  title: string;
  old_title: string | null;
  position: number | null;
  old_position: number | null;
  change: 'added' | 'removed' | 'changed' | 'unchanged';
  text_changed: boolean;
  renamed: boolean;
  reordered: boolean;
}

/** The comparison token binds both endpoints and the physical project location. */
export interface Comparison {
  token: string;
  chapters: ChapterChange[];
}

/** A missing endpoint means added or removed. Empty text remains a valid saved chapter. */
interface SavedChapter {
  id: string;
  title: string;
  content: string;
  disk_version: string;
  saved_at: string | null;
}

/** Selected-chapter readback, including the exact Markdown behind the highlighted diff. */
export interface Inspection {
  token: string;
  before: SavedChapter | null;
  after: SavedChapter | null;
  diff: string;
  diff_omitted?: boolean;
}

/** Never resolve an owner from the project that happens to be at a path after it moved. */
export function milestoneOwner(workspace: ProjectWorkspace, storyId: string): MilestoneOwner {
  return {
    project_path: workspace.root_path,
    resolved_root: workspace.resolved_root ?? '',
    project_id: workspace.project_id,
    story_id: storyId,
  };
}

/** The native command has no chapter-write operation. */
function request<T>(owner: MilestoneOwner, action: string, fields: Record<string, unknown> = {}) {
  return invokeCommand<T>('manuscript_milestones', { request: { ...owner, action, ...fields } });
}

/** Keep damaged-file warnings separate from healthy named snapshots. */
export function listMilestones(owner: MilestoneOwner, after?: string) {
  return request<{
    milestones: MilestoneSummary[];
    damaged: number;
    oversized?: number;
    next?: string | null;
  }>(owner, 'list', after ? { after } : {});
}

/** Send the name only. Native code reads the saved story under the project lock. */
export function captureMilestone(owner: MilestoneOwner, name: string) {
  return request<MilestoneSummary>(owner, 'capture', { name });
}

/** A null destination denotes the current saved story, never a live draft. */
export function compareMilestones(owner: MilestoneOwner, from: string, to: string | null) {
  return request<Comparison>(owner, 'compare', { from_id: from, to_id: to });
}

/** Reopen the immutable source and verify the comparison on every inspection or restore. */
export function inspectMilestone(
  owner: MilestoneOwner,
  from: string,
  to: string | null,
  token: string,
  documentId: string,
) {
  return request<Inspection>(owner, 'inspect', {
    from_id: from,
    to_id: to,
    token,
    document_id: documentId,
  });
}
