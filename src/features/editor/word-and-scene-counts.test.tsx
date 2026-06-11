/**
 * Tests Word and scene counts behavior for the editor feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Word And Scene Counts.
 */
import { expect, it } from 'vitest';

import { calculateManuscriptMetrics } from './word-and-scene-counts.store';

/**
 * Covers the behavior where the app counts manuscript words, scenes, and cursor location.
 */
it('counts manuscript words, scenes, and cursor location', () => {
  const content = '# Opening\nTwo words here.\n\n## Second scene\nLyra waits.';
  const metrics = calculateManuscriptMetrics(content, '# Opening\nTwo'.length);

  expect(metrics).toEqual({
    wordCount: 8,
    sceneCount: 2,
    line: 2,
    column: 4,
  });
});
