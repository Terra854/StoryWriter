/** Shared with Rust so drafts, reopened chapters and navigation use the same break rules. */
import { expect, it } from 'vitest';
import examples from '../../../tests/fixtures/scene-boundaries.json';
import { parseOutlineNavigationItems } from './outline-navigation.store';
import { calculateManuscriptMetrics } from './word-and-scene-counts.store';

for (const [source, scenes, words, breaks] of examples) {
  it('projects raw UTF-16 landmarks and counts for ' + JSON.stringify(source), () => {
    const text = String(source);
    expect(calculateManuscriptMetrics(text)).toMatchObject({
      sceneCount: scenes,
      wordCount: words,
    });
    const items = parseOutlineNavigationItems(text);
    expect(
      items
        .filter((item) => item.id.startsWith('scene-') && item.title.startsWith('Scene break'))
        .map((item) => item.position),
    ).toEqual(breaks);
    if (text.includes('Fake')) expect(items).toEqual([]);
  });
}
