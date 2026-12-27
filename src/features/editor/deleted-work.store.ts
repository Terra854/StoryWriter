/** Match both live and unavailable tabs against the same qualified deletion target. */
import type { WorkspaceOpenDocumentTab } from '../workspace/projectWorkspace.types';
import type { OpenDocumentTab } from './multiple-document-tabs.types';

/** Omitting the chapter identifies the whole story. World entries have independent IDs. */
export type DeleteTarget = { storyId: string; documentId?: string } | { entryId: string };

/** Only the current in-memory generation knows if a save or author edit is still outstanding. */
type TabState = Pick<
  OpenDocumentTab,
  'kind' | 'storyId' | 'documentId' | 'entryId' | 'dirty' | 'saving'
>;

/** Share the guard across confirmation and dispatch to close the edit-during-confirmation window. */
export const deletionWarning =
  'Save your changes or close the edited tabs and discard changes before deleting. Wait for any save to finish.';

/** The same chapter ID in a different story is a separate owner. */
function matches(tab: TabState, target: DeleteTarget) {
  return 'entryId' in target
    ? tab.kind === 'worldEntry' && tab.entryId === target.entryId
    : tab.kind === 'manuscript' &&
        tab.storyId === target.storyId &&
        (!target.documentId || tab.documentId === target.documentId);
}

/** Unavailable tabs use persisted keys and may lack loaded content. */
export function deletedSessionTab(tab: WorkspaceOpenDocumentTab, target: DeleteTarget) {
  // A damaged descriptor can retain only its serialized key. Never fall back to
  // comparing an unqualified chapter ID when the story field is missing.
  if ('entryId' in target) {
    return (
      tab.kind === 'world_entry' &&
      (tab.entry_id ? tab.entry_id === target.entryId : tab.id === `world-entry:${target.entryId}`)
    );
  }
  if (tab.kind === 'world_entry') return false;
  const owner = `${target.storyId}:`;
  return (
    (tab.story_id ? tab.story_id === target.storyId : tab.id.startsWith(owner)) &&
    (!target.documentId ||
      (tab.document_id
        ? tab.document_id === target.documentId
        : tab.id === owner + target.documentId))
  );
}

/** In-flight saves are blocked even if no further changes have been typed. */
export function deletionBlocked(tabs: TabState[], target: DeleteTarget) {
  return tabs.some((tab) => matches(tab, target) && (tab.dirty || tab.saving));
}

/** Never discard a new edit that appeared while a native deletion was in flight. */
export function survivingTabs<T extends TabState>(tabs: T[], target: DeleteTarget): T[] {
  return tabs.filter((tab) => !matches(tab, target) || tab.dirty || tab.saving);
}
