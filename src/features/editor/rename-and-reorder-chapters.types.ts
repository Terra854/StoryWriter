/**
 * Defines TypeScript contracts for Rename and reorder chapters. These shapes mirror backend
 * responses, project files, or shared UI state used by the editor code.
 */
import type {
  ProjectDocumentContent,
  ProjectWorkspace,
  WorkspaceDocument,
} from '../workspace/projectWorkspace.types';

/**
 * Describes the Rename Chapter Input shape used by the Rename and reorder chapters workflow.
 */
export interface RenameChapterInput {
  storyId: string;
  documentId: string;
  title: string;
}

/**
 * Describes the Rename Chapter Result shape used by the Rename and reorder chapters workflow.
 */
export interface RenameChapterResult {
  versions: ChapterVersionChange[];
  document: WorkspaceDocument;
  workspace: ProjectWorkspace;
  activeDocument: ProjectDocumentContent | null;
}

/**
 * Describes the Reorder Chapters Input shape used by the Rename and reorder chapters workflow.
 */
export interface ReorderChaptersInput {
  storyId: string;
  orderedDocumentIds: string[];
}

/**
 * Describes the Reorder Chapters Result shape used by the Rename and reorder chapters
 * workflow.
 */
export interface ReorderChaptersResult {
  versions: ChapterVersionChange[];
  documents: WorkspaceDocument[];
  workspace: ProjectWorkspace;
}

/** A metadata acknowledgement can only advance the version the command actually checked. */
export interface ChapterVersionChange {
  story_id: string;
  document_id: string;
  previous: string;
  disk_version: string;
}
