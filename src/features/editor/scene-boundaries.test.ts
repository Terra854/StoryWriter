/** Shared with Rust so drafts, reopened chapters and navigation use the same break rules. */
import { expect, it } from 'vitest';
import examples from '../../../tests/fixtures/scene-boundaries.json';
import {
  parseOutlineNavigationItems,
  buildOutlineNavigationModel,
} from './outline-navigation.store';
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

/** Repeated consumers share immutable ranges but raw newline changes invalidate positions. */
it('reuses raw projections and counts apostrophes like the Unicode reference', () => {
  const content = "İ'Isn’t 📖 𝕬''a\r\n***\r# Last\nनमस्ते 1’2";
  const metrics = calculateManuscriptMetrics(content);
  const model = buildOutlineNavigationModel({ content });
  expect(metrics.sceneCount).toBe(2);
  expect(metrics.wordCount).toBe(
    content.match(/[\p{Alphabetic}\p{N}]+(?:['’][\p{Alphabetic}\p{N}]+)*/gu)?.length,
  );
  expect(parseOutlineNavigationItems(content)).toBe(model.items);
  expect(buildOutlineNavigationModel({ content }).scenes).toBe(model.scenes);
  expect(parseOutlineNavigationItems(content.replace('\r\n', '\n'))[0].position).toBe(
    content.indexOf('***') - 1,
  );
});
