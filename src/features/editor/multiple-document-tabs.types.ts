/**
 * Defines TypeScript contracts for Multiple document tabs. These shapes mirror backend
 * responses, project files, or shared UI state used by the editor code.
 */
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
