/**
 * Tests Inline entity links behavior for the context feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app context assembly frontend behavior for Inline Entity Links.
 */
import { expect, it } from 'vitest';

import { buildInlineEntityLinks, resolveEntityMentions } from './inline-entity-links.store';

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

/** Both common ASCII and expanding lowercase input must keep the exact original offsets. */
it('preserves the original alias range on fast and Unicode paths', () => {
  const entries = [
    {
      id: 'a',
      name: 'Rae',
      aliases: [],
      project_id: 'p',
      category_id: 'people',
      status: 'draft',
      summary: '',
      notes_path: '',
      pinned: false,
    },
  ];
  for (const text of ['At RAE.', 'İ𝕬 RAE.', 'x'.repeat(250000) + ' RAE.']) {
    const hits = buildInlineEntityLinks(text, entries, 'c');
    expect(hits.map((h) => [h.range_start, h.range_end])).toEqual([
      [text.length - 4, text.length - 1],
    ]);
  }
  expect(buildInlineEntityLinks('Rae', [], 'c')).toEqual([]);
});

/** A filtered link array may be recreated on every render, but owner edits invalidate the projection. */
it('shares exact content and owners while preserving expanded and astral offsets', () => {
  const owners = [
    {
      id: 'a',
      project_id: 'p',
      category_id: 'c',
      name: 'Rae',
      aliases: ['ΟΣ', '𐐀'],
      status: 'draft',
      summary: '',
      notes_path: '',
      pinned: false,
    },
  ];
  const source = 'İİ ’ ΟΣ 𐐨 Rae';
  const first = resolveEntityMentions(source, owners, []);
  expect(first.map((hit) => source.slice(hit.start, hit.end))).toEqual(['ΟΣ', '𐐨', 'Rae']);
  expect(resolveEntityMentions(source, owners, [])).toBe(first);
  expect(resolveEntityMentions(source + '!', owners)).not.toBe(first);
  expect(resolveEntityMentions(source, [{ ...owners[0], aliases: [] }])).toHaveLength(1);
  const links = buildInlineEntityLinks(source, owners, 'doc');
  const linked = resolveEntityMentions(source, owners, links);
  expect(linked).not.toBe(first);
  expect(resolveEntityMentions(source, owners, links.slice())).toBe(linked);
  expect(
    resolveEntityMentions(
      source,
      owners,
      links.map((l) => ({ ...l, status: 'verified' as const })),
    )[0].explicit,
  ).toBe(true);
});
