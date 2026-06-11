/**
 * Owns client-side state transitions for Rename and reorder chapters. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { WorkspaceDocument } from '../workspace/projectWorkspace.types';
import type { ReorderChaptersInput } from './rename-and-reorder-chapters.types';

/**
 * Performs the reorder Document Ids operation used by the Rename and reorder chapters
 * workflow.
 */
export function reorderDocumentIds(
  documents: WorkspaceDocument[],
  documentId: string,
  direction: -1 | 1,
): ReorderChaptersInput | null {
  const sorted = documents.slice().sort((left, right) => left.display_order - right.display_order);
  const index = sorted.findIndex((document) => document.id === documentId);
  const nextIndex = index + direction;
  if (index < 0 || nextIndex < 0 || nextIndex >= sorted.length) return null;

  const orderedDocumentIds = sorted.map((document) => document.id);
  const [moved] = orderedDocumentIds.splice(index, 1);
  orderedDocumentIds.splice(nextIndex, 0, moved);

  return {
    storyId: sorted[index].story_id,
    orderedDocumentIds,
  };
}
