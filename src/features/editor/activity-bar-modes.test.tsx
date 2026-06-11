/**
 * Tests Activity bar modes behavior for the editor feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Activity Bar Modes.
 */
import { expect, it } from 'vitest';

import { buildCommandPaletteItems } from '../workspace/command-palette.store';
import { buildActivityModeState } from './activity-bar-modes.store';

/**
 * Covers the behavior where the app describes real and unavailable activity modes with clear messages.
 */
it('describes real and unavailable activity modes with clear messages', () => {
  expect(
    buildActivityModeState('files', { documentCount: 2, aiConfigured: false, revisionCount: 0 }),
  ).toMatchObject({
    enabled: true,
    itemCount: 2,
  });
  expect(
    buildActivityModeState('ai', { documentCount: 2, aiConfigured: false, revisionCount: 0 }),
  ).toMatchObject({
    enabled: false,
    emptyMessage: 'Configure a model profile before running AI workflows.',
  });
});

/**
 * Covers the behavior where the app exposes activity mode switches through the command palette.
 */
it('exposes activity mode switches through the command palette', () => {
  const titles = buildCommandPaletteItems({
    projectOpen: true,
    activeDocument: true,
    aiConfigured: false,
    unsavedChanges: false,
    alternateDocumentCount: 1,
    openDocumentCount: 1,
  }).map((item) => item.title);

  expect(titles).toContain('Show Stories Panel');
  expect(titles).toContain('Show Search Panel');
  expect(titles).toContain('Show AI Panel');
  expect(titles).toContain('Show Revisions Panel');
});
