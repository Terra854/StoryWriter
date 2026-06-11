/**
 * Defines TypeScript contracts for Create world entries. These shapes mirror backend
 * responses, project files, or shared UI state used by the world code.
 */
import type { ProjectWorkspace, WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';

/**
 * Describes the Create World Entry Input shape used by the Create world entries workflow.
 */
export interface CreateWorldEntryInput {
  categoryId: string;
  name: string;
  status: string;
  summary: string;
}

/**
 * Describes the Create World Entry Result shape used by the Create world entries workflow.
 */
export interface CreateWorldEntryResult {
  entry: WorkspaceWorldEntry;
  workspace: ProjectWorkspace;
}
