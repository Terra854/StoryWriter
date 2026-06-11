/**
 * Renders the Create world entries interface for the world feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';

/**
 * Describes the Create World Entries View Props shape used by the Create world entries
 * workflow.
 */
interface CreateWorldEntriesViewProps {
  entries: WorkspaceWorldEntry[];
}

/**
 * Renders or coordinates Create World Entries View for the Create world entries UI flow.
 */
export function CreateWorldEntriesView({ entries }: CreateWorldEntriesViewProps) {
  return <span>{entries.length} world entries</span>;
}
