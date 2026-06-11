/**
 * Tests Save and save all behavior for the editor feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Save And Save All.
 */
import { expect, it } from 'vitest';

import { createOpenDocumentTab } from './multiple-document-tabs.store';
import { countDirtyTabs, saveAllDirtyTabs } from './save-and-save-all.store';

/**
 * Covers the behavior where the app saves only dirty document tabs.
 */
it('saves only dirty document tabs', async () => {
  const clean = createOpenDocumentTab({
    storyId: 's',
    documentId: 'one',
    title: 'One',
    content: 'A',
  });
  const dirty = {
    ...createOpenDocumentTab({ storyId: 's', documentId: 'two', title: 'Two', content: 'B' }),
    content: 'Changed',
    dirty: true,
  };
  const result = await saveAllDirtyTabs([clean, dirty], async (tab) => ({
    ...tab,
    savedContent: tab.content,
    dirty: false,
  }));

  expect(countDirtyTabs([clean, dirty])).toBe(1);
  expect(result.failedCount).toBe(0);
  expect(result.savedTabs.every((tab) => !tab.dirty)).toBe(true);
});
