/**
 * Tests Create world categories behavior for the world feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app worldbuilding frontend behavior for Create World Categories.
 */
import { expect, it } from 'vitest';

import { buildWorldCategoryDraft, worldCategoryToDraft } from './create-world-categories.store';

/**
 * Covers the behavior where the app builds drafts from saved world categories.
 */
it('builds drafts from saved world categories', () => {
  expect(
    worldCategoryToDraft({
      id: 'cat_chars',
      project_id: 'p',
      name: 'Character',
      plural_name: 'Characters',
      icon_key: 'user',
      accent_color: '#d8a76f',
      display_order: 1,
      default_open: true,
    }),
  ).toMatchObject({
    id: 'cat_chars',
    name: 'Character',
    plural_name: 'Characters',
  });
});

/**
 * Covers the behavior where the app creates a usable draft from a category name.
 */
it('creates a usable draft from a category name', () => {
  expect(buildWorldCategoryDraft('Faction')).toMatchObject({
    name: 'Faction',
    plural_name: 'Factions',
    icon_key: 'scroll',
  });
});
