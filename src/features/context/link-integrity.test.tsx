/** Editor decorations, suggestions and author choices must agree about the same original occurrence. */
import { expect, it } from 'vitest';
import { render } from '@testing-library/react';
import { ManuscriptEditor } from '../../shared/components/ManuscriptEditor';
import { inlineEntityLinksExtension } from './inline-entity-links.extension';
import { buildAutomaticContextSuggestions } from './automatic-context-suggestions.store';
import { linksForSource, resolveEntityMentions, scanMentions } from './inline-entity-links.store';
import type { InlineEntityLink } from './inline-entity-links.types';

/** Deliberately give two entries the same name so unresolved choices stay visible. */
const entries = ['captain', 'general', 'guard'].map((id, i) => ({
  id,
  name: 'Person ' + i,
  aliases: i === 2 ? [] : ['Nara', i === 0 ? 'Night' : 'Watch'],
  project_id: 'p',
  status: 'draft',
  notes_path: '',
  category_id: 'c',
  pinned: false,
  summary: '',
}));

/** Mirror the desktop's exact saved range and 24-scalar neighborhood. */
function binding(raw: string, quote: string, start: number, owner: string): InlineEntityLink {
  const end = start + quote.length;
  return {
    id: 'l' + start,
    document_id: 'd',
    entry_id: owner,
    text: quote,
    range_start: start,
    range_end: end,
    status: 'verified',
    anchor: {
      title: 'Title',
      story_name: null,
      source: { project_id: 'p', story_id: 's', kind: 'manuscript', document_id: 'd' },
      field: 'body',
      start,
      end,
      quote,
      before: Array.from(raw.slice(0, start)).slice(-24).join(''),
      after: Array.from(raw.slice(end)).slice(0, 24).join(''),
      version: 'saved',
    },
  };
}

it('does not transfer two distinct bindings to a single surviving name', () => {
  const raw = 'Captain Nara went east. General Nara went west.';
  const links = linksForSource(
    [
      binding(raw, 'Nara', raw.indexOf('Nara'), 'captain'),
      binding(raw, 'Nara', raw.lastIndexOf('Nara'), 'general'),
    ],
    raw,
  );
  const after = 'Captain Nara went east.';
  const mentions = resolveEntityMentions(after, entries, links);
  expect(mentions).toHaveLength(1);
  expect(mentions[0].entryId).not.toBe('general');
  expect(
    buildAutomaticContextSuggestions({ entries, activeText: after, links }).some(
      (s) => s.candidate.id === 'general',
    ),
  ).toBe(false);
  expect(resolveEntityMentions(raw, entries, links).map((m) => m.entryId)).toEqual([
    'captain',
    'general',
  ]);
  expect(resolveEntityMentions(after, entries, [links[1]])[0].entryId).toBeUndefined();
});

it('keeps 48 saved owners in 800 identical neighborhoods without multiplying rows', () => {
  const sentence = 'x'.repeat(24) + ' Nara ' + 'y'.repeat(24) + '\n';
  const raw = sentence.repeat(800);
  const links = linksForSource(
    Array.from({ length: 48 }, (_, i) =>
      binding(raw, 'Nara', sentence.length * i + 25, i % 2 ? 'general' : 'captain'),
    ),
    raw,
  );
  const saved = resolveEntityMentions(raw, entries, links);
  expect(saved).toHaveLength(800);
  expect(saved.filter((hit) => hit.explicit)).toHaveLength(48);
  // Losing all but one identical copy is still ambiguous, even with one saved owner.
  expect(resolveEntityMentions(sentence, entries, [links[47]])[0].entryId).toBeUndefined();
  const changed = resolveEntityMentions(raw + '!', entries, links);
  expect(changed).toHaveLength(800);
  expect(changed.some((m) => m.explicit)).toBe(false);
});

it('projects a bound multiline quote and repeated name across original CRLF, CR and emoji', () => {
  const raw = '😀\r\nNight\r\nWatch.\rFirst\r\nNara acts. Second\r\nNara acts.';
  const links = linksForSource(
    ['Night\r\nWatch', 'Nara'].map((q) => binding(raw, q, raw.indexOf(q), 'guard')),
    raw,
  );
  const extensions = inlineEntityLinksExtension(entries, 'd', undefined, undefined, links);
  const ui = render(
    <ManuscriptEditor
      documentKey="linked"
      value={raw}
      onChange={() => {}}
      extensions={extensions}
    />,
  );
  const marks = [...ui.container.querySelectorAll('.cm-entity-link')];
  expect(marks.map((m) => m.textContent)).toEqual(['Night', 'Watch', 'Nara']);
  expect(marks.every((m) => m.getAttribute('data-entry-id') === 'guard')).toBe(true);
});

/** A manually bound quote can outlive a rename and no longer match any automatic label. */
it('offers the prior owner for explicit repair without inferring a clickable target', () => {
  const text = 'First sentinel. Second sentinel.';
  const stale = { ...binding(text, 'sentinel', 6, 'guard'), status: 'ambiguous' };
  const hits = resolveEntityMentions(text, entries, [stale]);
  expect(hits).toHaveLength(2);
  for (const hit of hits) {
    expect(hit.entryId).toBeUndefined();
    expect(hit.replaceLinkId).toBe(stale.id);
    expect(hit.candidates).toEqual(['guard']);
  }
});

it('keeps bounded updates equivalent to full scans on long lines with overlapping aliases', () => {
  const owners = [
    ...entries,
    { ...entries[2], aliases: ['Lady Nara', 'Nara\nNight', 'Night Watch', 'İ', '𐐀'] },
  ];
  const left = 'İ '.repeat(6200) + 'Lady ';
  const right = 'Night Watch. 𐐨 ' + 'Y'.repeat(14000);
  const links = [binding(left + right, 'Lady', left.length - 5, 'guard')];
  for (const edit of ['Nara\n', 'Nara\r\n', '', 'Nara', ' Nara \nNara\n', '𐐨 ', 'İ ']) {
    const source = left + edit + right;
    expect(resolveEntityMentions(source, owners, links)).toEqual(
      scanMentions(source, owners, links),
    );
  }
});
