/**
 * Renders the side-panel surface for Create world categories. The panel presents derived
 * project state while persistence continues through feature APIs.
 */
import type { WorkspaceWorldCategory } from '../workspace/projectWorkspace.types';

/**
 * Renders or coordinates World Category Count Panel for the Create world categories UI flow.
 */
export function WorldCategoryCountPanel({ categories }: { categories: WorkspaceWorldCategory[] }) {
  return <span>{categories.length}</span>;
}
