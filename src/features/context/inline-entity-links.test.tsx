/**
 * Tests Inline entity links behavior for the context feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app context assembly frontend behavior for Inline Entity Links.
 */
import { expect, it } from 'vitest';

import {
  buildInlineEntityLinks,
  resolveEntityMentions,
  scanMentions,
} from './inline-entity-links.store';

/** An unchanged suffix may shift offsets, but overlapping and tied aliases still resolve exactly. */
it('matches complete scans across large Unicode line edits, splits, joins and replacements', () => {
  const owner = {
    id: 'a',
    name: 'Rae',
    aliases: ['Lady Rae', 'İ', '𐐀'],
    project_id: 'p',
    category_id: 'c',
    status: 'draft',
    summary: '',
    notes_path: '',
    pinned: false,
  };
  const entries = [owner, { ...owner, id: 'b', name: 'Lady Rae', aliases: ['ΟΣ'] }];
  const left = 'ΟΣ Rae.\r\n' + 'lorem ipsum. '.repeat(680) + '\nLady ';
  const right = 'Rae 𐐨\rİ.\r\nRae\n';
  let text = left + right;
  const initial = resolveEntityMentions(text, entries);
  for (const change of ['\n', '\r\n', '\r', 'İ ', '𐐨', '', 'Rae\nLady ', 'Rae\nRae\n']) {
    text = left + change + right;
    const result = resolveEntityMentions(text, entries);
    expect(result).toEqual(scanMentions(text, entries, []));
    expect(result[0]).toBe(initial[0]);
  }
  for (const next of [
    'İ' + text,
    text.slice(1),
    text.replace('ΟΣ', 'Lady Rae') + 'Rae',
    text + 'Rae',
  ]) {
    expect(resolveEntityMentions(next, entries)).toEqual(scanMentions(next, entries, []));
  }
});

/** A second copy far outside the viewport invalidates a previously unique author's choice. */
it('uses global matches for explicit quotes and aliases that span multiple lines', () => {
  const entries = [
    {
      id: 'a',
      name: 'Rae',
      aliases: ['Night\nWatch'],
      project_id: 'p',
      category_id: 'c',
      status: 'draft',
      summary: '',
      notes_path: '',
      pinned: false,
    },
  ];
  const text = 'Rae\n' + 'no hits\n'.repeat(1200) + 'Night\nWatch';
  const [first] = buildInlineEntityLinks(text, entries, 'doc');
  const links = [{ ...first, status: 'verified' as const }];
  expect(resolveEntityMentions(text, entries, links)[0].explicit).toBe(true);
  const repeated = resolveEntityMentions(text + '\nRae', entries, links);
  expect(repeated.map((hit) => hit.unresolved)).toEqual([true, false, true]);
  expect(resolveEntityMentions(text.replace('Watch', 'Watched'), entries)).toHaveLength(1);
});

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
