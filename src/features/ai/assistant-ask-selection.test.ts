/**
 * Tests Assistant ask selection behavior for the ai feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Assistant Ask Selection.
 */
import { expect, it } from 'vitest';

import { assistantAskSelectionExtension } from './assistant-ask-selection.extension';

/**
 * Covers the behavior where the app creates CodeMirror extensions for Assistant Ask mode selection highlighting.
 */
it('creates CodeMirror extensions for Assistant Ask mode selection highlighting', () => {
  expect(
    assistantAskSelectionExtension({
      start: 4,
      end: 12,
      text: 'selected',
    }).length,
  ).toBeGreaterThan(0);

  expect(assistantAskSelectionExtension(null).length).toBeGreaterThan(0);
});
