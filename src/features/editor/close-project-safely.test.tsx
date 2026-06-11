/**
 * Tests Close project safely behavior for the editor feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Close Project Safely.
 */
import { expect, it } from 'vitest';

import { createOpenDocumentTab } from './multiple-document-tabs.store';
import { buildCloseProjectSafetyState } from './close-project-safely.store';

/**
 * Covers the behavior where the app requires a close decision when any document tab is dirty.
 */
it('requires a close decision when any document tab is dirty', () => {
  const clean = createOpenDocumentTab({
    storyId: 's',
    documentId: 'one',
    title: 'One',
    content: '',
  });
  const dirty = { ...clean, id: 's:two', documentId: 'two', dirty: true };

  expect(buildCloseProjectSafetyState([clean]).canCloseImmediately).toBe(true);
  expect(buildCloseProjectSafetyState([clean, dirty])).toMatchObject({
    dirtyCount: 1,
    canCloseImmediately: false,
  });
});
