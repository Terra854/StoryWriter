/**
 * Defines TypeScript contracts for Create stories. These shapes mirror backend responses,
 * project files, or shared UI state used by the editor code.
 */
import type {
  ProjectDocumentContent,
  ProjectWorkspace,
  WorkspaceStory,
} from '../workspace/projectWorkspace.types';

/**
 * Describes the Create Story Input shape used by the Create stories workflow.
 */
export interface CreateStoryInput {
  name: string;
  kind: string;
  status: string;
  timelineAnchor: string | null;
  logline: string;
}

/**
 * Describes the Create Story Result shape used by the Create stories workflow.
 */
export interface CreateStoryResult {
  story: WorkspaceStory;
  workspace: ProjectWorkspace;
  activeDocument: ProjectDocumentContent;
}
