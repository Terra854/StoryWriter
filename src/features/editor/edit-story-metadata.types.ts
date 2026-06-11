/**
 * Defines TypeScript contracts for Edit story metadata. These shapes mirror backend responses,
 * project files, or shared UI state used by the editor code.
 */
import type { ProjectWorkspace, WorkspaceStory } from '../workspace/projectWorkspace.types';

/**
 * Describes the Edit Story Metadata Input shape used by the Edit story metadata workflow.
 */
export interface EditStoryMetadataInput {
  storyId: string;
  name: string;
  kind: string;
  status: string;
  logline: string;
  timelineAnchor: string | null;
}

/**
 * Describes the Edit Story Metadata Result shape used by the Edit story metadata workflow.
 */
export interface EditStoryMetadataResult {
  story: WorkspaceStory;
  workspace: ProjectWorkspace;
}
