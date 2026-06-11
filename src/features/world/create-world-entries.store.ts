/**
 * Owns client-side state transitions for Create world entries. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type {
  WorkspaceWorldCategory,
  WorkspaceWorldEntry,
} from '../workspace/projectWorkspace.types';

/**
 * Performs the world Entries For Category operation used by the Create world entries workflow.
 */
export function worldEntriesForCategory(
  entries: WorkspaceWorldEntry[],
  category: WorkspaceWorldCategory,
): WorkspaceWorldEntry[] {
  return entries.filter((entry) => entry.category_id === category.id);
}

/**
 * Performs the can Create World Entry operation used by the Create world entries workflow.
 */
export function canCreateWorldEntry(categoryId: string | null | undefined): boolean {
  return Boolean(categoryId?.trim());
}
