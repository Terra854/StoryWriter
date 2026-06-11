/**
 * Owns client-side state transitions for Save and save all. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { OpenDocumentTab } from './multiple-document-tabs.types';
import type { SaveAllResult, SaveDocumentTab } from './save-and-save-all.types';

/**
 * Performs the count Dirty Tabs operation used by the Save and save all workflow.
 */
export function countDirtyTabs(tabs: OpenDocumentTab[]): number {
  return tabs.filter((tab) => tab.dirty).length;
}

/** Saves every dirty tab in sequence so failures can stop before later writes occur. */
export async function saveAllDirtyTabs(
  tabs: OpenDocumentTab[],
  saveTab: SaveDocumentTab,
): Promise<SaveAllResult> {
  const savedTabs: OpenDocumentTab[] = [];
  let savedCount = 0;
  let failedCount = 0;

  for (const tab of tabs) {
    if (!tab.dirty) {
      savedTabs.push(tab);
      continue;
    }

    try {
      savedTabs.push(await saveTab(tab));
      savedCount += 1;
    } catch {
      failedCount += 1;
      savedTabs.push(tab);
    }
  }

  return {
    savedTabs,
    savedCount,
    failedCount,
  };
}
