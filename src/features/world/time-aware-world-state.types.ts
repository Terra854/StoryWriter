/**
 * Defines TypeScript contracts for Time aware world state. These shapes mirror backend
 * responses, project files, or shared UI state used by the world code.
 */
import type { ProjectWorkspace, WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';
import type { WorldEntryFactDraft } from './edit-world-entries.types';

/**
 * Describes the Time Aware World State shape used by the Time aware world state workflow.
 */
export interface TimeAwareWorldState {
  entry: WorkspaceWorldEntry;
  year: number;
  active_facts: WorldEntryFactDraft[];
  inactive_facts: WorldEntryFactDraft[];
  context_facts: WorldEntryFactDraft[];
  workspace: ProjectWorkspace;
}
