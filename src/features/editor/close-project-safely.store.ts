/**
 * Owns client-side state transitions for Close project safely. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { OpenDocumentTab } from './multiple-document-tabs.types';
import type { CloseProjectSafetyState } from './close-project-safely.types';

/**
 * Performs the build Close Project Safety State operation used by the Close project safely
 * workflow.
 */
export function buildCloseProjectSafetyState(tabs: OpenDocumentTab[]): CloseProjectSafetyState {
  const dirtyCount = tabs.filter((tab) => tab.dirty).length;
  return {
    dirtyCount,
    canCloseImmediately: dirtyCount === 0,
    message:
      dirtyCount === 0
        ? 'No unsaved documents.'
        : `${dirtyCount} document${dirtyCount === 1 ? '' : 's'} have unsaved changes.`,
  };
}
