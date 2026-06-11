/**
 * Tests Create world entries behavior for the world feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app worldbuilding frontend behavior for Create World Entries.
 */
import { expect, it } from 'vitest';

import { canCreateWorldEntry, worldEntriesForCategory } from './create-world-entries.store';

/**
 * Covers the behavior where the app filters world entries by category.
 */
it('filters world entries by category', () => {
  const entries = [
    {
      id: 'lyra',
      project_id: 'p',
      category_id: 'cat_chars',
      name: 'Lyra',
      aliases: [],
      status: 'draft',
      summary: '',
      notes_path: '',
      pinned: false,
    },
    {
      id: 'citadel',
      project_id: 'p',
      category_id: 'cat_places',
      name: 'Citadel',
      aliases: [],
      status: 'canon',
      summary: '',
      notes_path: '',
      pinned: false,
    },
  ];
  const category = {
    id: 'cat_chars',
    project_id: 'p',
    name: 'Character',
    plural_name: 'Characters',
    icon_key: 'user',
    accent_color: '#d8a76f',
    display_order: 1,
    default_open: true,
  };

  expect(worldEntriesForCategory(entries, category)).toEqual([entries[0]]);
});

/**
 * Covers the behavior where the app requires a category before creating an entry.
 */
it('requires a category before creating an entry', () => {
  expect(canCreateWorldEntry('cat_chars')).toBe(true);
  expect(canCreateWorldEntry('')).toBe(false);
});
