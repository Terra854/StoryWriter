/**
 * Defines TypeScript contracts for Multiple document tabs. These shapes mirror backend
 * responses, project files, or shared UI state used by the editor code.
 */
import type { WorkspaceEntityLink } from '../workspace/projectWorkspace.types';

export type OpenDocumentTabKind = 'manuscript' | 'worldEntry';

/**
 * Describes the Open Document Tab shape used by the Multiple document tabs workflow.
 */
export interface OpenDocumentTab {
  id: string;
  kind: OpenDocumentTabKind;
  storyId: string | null;
  documentId: string | null;
  entryId: string | null;
  title: string;
  content: string;
  /** Monotonic across author edits. Save acknowledgements update only their own baseline. */
  generation: number;
  submittedGeneration: number | null;
  revisionGeneration: number;
  pendingClose: boolean;
  entityLinks?: WorkspaceEntityLink[];
  diskVersion: string | null;
  /** Null rejects an unverified legacy recovery ancestor. Live tabs use their disk version. */
  baselineVersion?: string | null;
  metadataVersion?: string;
  factsVersion?: string;
  /** Explicitly discarding edits starts a new undo history for this tab. */
  reloadEpoch?: number;
  savedTitle: string;
  savedContent: string;
  wordCount: number;
  sceneCount: number;
  lastSavedAt: string | null;
  historyUndoDepth: number;
  savedUndoDepth: number;
  dirty: boolean;
  saving: boolean;
  revisionSource?: string | null;
  revisionSummary?: string | null;
}

/**
 * Describes the Open Document Tab Input shape used by the Multiple document tabs workflow.
 */
export interface OpenDocumentTabInput {
  kind?: OpenDocumentTabKind;
  entityLinks?: WorkspaceEntityLink[];
  diskVersion?: string | null;
  metadataVersion?: string;
  factsVersion?: string;
  storyId?: string | null;
  documentId?: string | null;
  entryId?: string | null;
  title: string;
  content: string;
  wordCount?: number;
  sceneCount?: number;
  lastSavedAt?: string | null;
  revisionSource?: string | null;
  revisionSummary?: string | null;
}
