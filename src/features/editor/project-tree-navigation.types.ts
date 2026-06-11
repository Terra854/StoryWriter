/**
 * Defines TypeScript contracts for Project tree navigation. These shapes mirror backend
 * responses, project files, or shared UI state used by the editor code.
 */
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';

/**
 * Describes the Project Tree Document Node shape used by the Project tree navigation workflow.
 */
export interface ProjectTreeDocumentNode {
  id: string;
  storyId: string;
  documentId: string;
  title: string;
  active: boolean;
  dirty: boolean;
}

/**
 * Describes the Project Tree Story Node shape used by the Project tree navigation workflow.
 */
export interface ProjectTreeStoryNode {
  id: string;
  title: string;
  active: boolean;
  documents: ProjectTreeDocumentNode[];
}

/**
 * Describes the Project Tree Model shape used by the Project tree navigation workflow.
 */
export interface ProjectTreeModel {
  stories: ProjectTreeStoryNode[];
  worldEntryCount: number;
}

/**
 * Describes the Project Tree Build Input shape used by the Project tree navigation workflow.
 */
export interface ProjectTreeBuildInput {
  workspace: ProjectWorkspace | null;
  activeTabId: string | null;
  dirtyTabIds?: string[];
}
