/**
 * Defines TypeScript contracts for Create chapters. These shapes mirror backend responses,
 * project files, or shared UI state used by the editor code.
 */
import type {
  ProjectDocumentContent,
  ProjectWorkspace,
  WorkspaceDocument,
} from '../workspace/projectWorkspace.types';

/**
 * Describes the Create Chapter Input shape used by the Create chapters workflow.
 */
export interface CreateChapterInput {
  storyId: string | null;
  title: string;
  kind: string;
  status: string;
}

/**
 * Describes the Create Chapter Result shape used by the Create chapters workflow.
 */
export interface CreateChapterResult {
  document: WorkspaceDocument;
  workspace: ProjectWorkspace;
  activeDocument: ProjectDocumentContent;
}
