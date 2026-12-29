/**
 * Defines TypeScript contracts for Revision history. These shapes mirror backend responses,
 * project files, or shared UI state used by the revisions code.
 */
import type { ProjectDocumentContent, ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { WorldEntryDetails } from '../world/edit-world-entries.types';

/**
 * Names the Revision Target Type contract so related code can share one typed shape.
 */
export type RevisionTargetType = 'manuscript' | 'world_entry';

/**
 * Describes the Revision Target shape used by the Revision history workflow.
 */
export interface RevisionTarget {
  targetType: RevisionTargetType;
  storyId?: string | null;
  documentId?: string | null;
  entryId?: string | null;
  title: string;
}

/**
 * Describes the Revision Record shape used by the Revision history workflow.
 */
export interface RevisionRecord {
  id: string;
  target_type: RevisionTargetType | string;
  target_id: string;
  story_id?: string | null;
  document_id?: string | null;
  entry_id?: string | null;
  title: string;
  source: string;
  summary: string;
  patch_path?: string | null;
  snapshot_path: string;
  /** Only new records bind their source and contents to a checksum. */
  integrity?: string | null;
  word_count: number;
  created_at: string;
}

/**
 * Describes the List Revisions Result shape used by the Revision history workflow.
 */
export interface ListRevisionsResult {
  damaged_lines?: number[];
  manifest_version?: string;
  revisions: RevisionRecord[];
}

/**
 * Describes the Revision Source Count shape used by the Revision history workflow.
 */
export interface RevisionSourceCount {
  source: string;
  label: string;
  count: number;
}

/**
 * Describes the Revision Attribution Result shape used by the Revision history workflow.
 */
export interface RevisionAttributionResult {
  revisions: RevisionRecord[];
  counts: RevisionSourceCount[];
  manual_count: number;
  ai_assisted_count: number;
  restored_count: number;
  imported_count: number;
  system_count: number;
  latest_source?: string | null;
  trust_summary: string;
}

/**
 * Describes the Preview Revision Result shape used by the Revision history workflow.
 */
export interface PreviewRevisionResult {
  preview_token: string;
  world_snapshot?: { metadata: string; raw_facts: string | null } | null;
  revision: RevisionRecord;
  content: string;
}

/** Carry the UUID and canonical directory originally opened in this workspace. */
export interface RevisionOwner {
  project_id: string;
  resolved_root: string;
}

/**
 * Describes the Restore Revision Input shape used by the Revision history workflow.
 */
export interface RestoreRevisionInput {
  owner: RevisionOwner;
  previewToken: string;
  revisionId: string;
  expectedCurrentContent?: string | null;
  expectedDiskVersion?: string | null;
}

/**
 * Describes the Restore Revision Result shape used by the Revision history workflow.
 */
export interface RestoreRevisionResult {
  revision: RevisionRecord;
  created_revision?: RevisionRecord | null;
  restored_document?: ProjectDocumentContent | null;
  restored_world_entry?: WorldEntryDetails | null;
}

/**
 * Describes the Revision Restore Apply Result shape used by the Revision history workflow.
 */
export interface RevisionRestoreApplyResult {
  workspace?: ProjectWorkspace | null;
  document?: ProjectDocumentContent | null;
}
