/**
 * Defines TypeScript contracts for Edit manuscript text. These shapes mirror backend
 * responses, project files, or shared UI state used by the editor code.
 */
import type { ProjectDocumentContent } from '../workspace/projectWorkspace.types';

/**
 * Describes the Edit Manuscript Text Input shape used by the Edit manuscript text workflow.
 */
export interface EditManuscriptTextInput {
  /** The opened project, independent of a directory that can be reused. */
  projectId: string;
  resolvedRoot?: string;
  storyId: string;
  documentId: string;
  title?: string;
  content: string;
  diskVersion?: string | null;
  revisionSource?: string | null;
  revisionSummary?: string | null;
}

/**
 * Describes the Edit Manuscript Text Result shape used by the Edit manuscript text workflow.
 */
export interface EditManuscriptTextResult {
  activeDocument: ProjectDocumentContent;
}
