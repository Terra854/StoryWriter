/**
 * Renders the side-panel surface for Create world entries. The panel presents derived project
 * state while persistence continues through feature APIs.
 */
import type { WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';

/**
 * Renders or coordinates World Entry Count Panel for the Create world entries UI flow.
 */
export function WorldEntryCountPanel({ entries }: { entries: WorkspaceWorldEntry[] }) {
  return <span>{entries.length}</span>;
}
