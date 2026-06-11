/**
 * Owns client-side state transitions for Create world categories. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { WorkspaceWorldCategory } from '../workspace/projectWorkspace.types';
import type { WorldCategoryDraft } from './create-world-categories.types';

/**
 * Performs the world Category To Draft operation used by the Create world categories workflow.
 */
export function worldCategoryToDraft(category: WorkspaceWorldCategory): WorldCategoryDraft {
  return {
    id: category.id,
    name: category.name,
    plural_name: category.plural_name,
    icon_key: category.icon_key,
    accent_color: category.accent_color,
    default_open: category.default_open,
  };
}

/**
 * Performs the build World Category Draft operation used by the Create world categories
 * workflow.
 */
export function buildWorldCategoryDraft(name: string): WorldCategoryDraft {
  const trimmed = name.trim();
  return {
    name: trimmed,
    plural_name: `${trimmed}s`,
    icon_key: 'scroll',
    accent_color: '#d8a76f',
    default_open: true,
  };
}
