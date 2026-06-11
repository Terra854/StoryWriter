/**
 * Renders the Create world categories interface for the world feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { WorkspaceWorldCategory } from '../workspace/projectWorkspace.types';

/**
 * Describes the Create World Categories View Props shape used by the Create world categories
 * workflow.
 */
interface CreateWorldCategoriesViewProps {
  categories: WorkspaceWorldCategory[];
}

/**
 * Renders or coordinates Create World Categories View for the Create world categories UI flow.
 */
export function CreateWorldCategoriesView({ categories }: CreateWorldCategoriesViewProps) {
  return <span>{categories.length} world categories</span>;
}
