/**
 * Tests Inline entity links behavior for the context feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app context assembly frontend behavior for Inline Entity Links.
 */
import { expect, it } from 'vitest';

import { buildInlineEntityLinks } from './inline-entity-links.store';

/**
 * Covers the behavior where the app detects manuscript mentions for world entry names and aliases without overlapping
 * ranges.
 */
it('detects manuscript mentions for world entry names and aliases without overlapping ranges', () => {
  const links = buildInlineEntityLinks(
    'Lyra reached the Citadel. The bell did not answer Lyra.',
    [
      {
        id: 'entry_lyra',
        project_id: 'project-1',
        category_id: 'cat_character',
        name: 'Lyra',
        aliases: ['Bell Listener'],
        status: 'draft',
        summary: '',
        notes_path: 'world/entries/entry_lyra.md',
        pinned: false,
      },
      {
        id: 'entry_citadel',
        project_id: 'project-1',
        category_id: 'cat_location',
        name: 'Citadel',
        aliases: [],
        status: 'draft',
        summary: '',
        notes_path: 'world/entries/entry_citadel.md',
        pinned: false,
      },
    ],
    'chapter-1',
  );

  expect(links.map((link) => [link.text, link.entry_id])).toEqual([
    ['Lyra', 'entry_lyra'],
    ['Citadel', 'entry_citadel'],
    ['Lyra', 'entry_lyra'],
  ]);
});
