/** Shared with Rust so drafts, reopened chapters and navigation use the same break rules. */
import { expect, it } from 'vitest';
import examples from '../../../tests/fixtures/scene-boundaries.json';
import {
  parseOutlineNavigationItems,
  buildOutlineNavigationModel,
} from './outline-navigation.store';
import { calculateManuscriptMetrics } from './word-and-scene-counts.store';
import { editorOffset, sceneRanges, sourceOffset } from './scene-boundaries';

/** A pure LF, pure CR or mixed document must advance both delimiter cursors correctly.
 * Check visible line numbers and raw UTF-16 spans separately, including unterminated EOF. */
it('keeps exact landmark positions across adjacent and mixed newline sequences', () => {
  for (const a of ['\r', '\n', '\r\n']) {
    for (const b of ['\r', '\n', '\r\n']) {
      const lines = [
        '😀 prose',
        '   ',
        '\t# Dawn',
        '***',
        '   cHaPtEr IV',
        'scENE 7: Dusk',
        'tail',
      ];
      const positions: number[] = [];
      let source = '';
      for (const [i, line] of lines.entries()) {
        positions.push(source.length);
        source += line;
        if (i < lines.length - 1) source += i % 2 ? b : a;
      }
      const outline = buildOutlineNavigationModel({ content: source });
      expect(outline.scenes).toEqual([
        { start: 0, end: positions[2] + lines[2].length },
        { start: positions[4], end: source.length },
      ]);
      expect(outline.items.map((item) => [item.line, item.position, item.title])).toEqual([
        [3, positions[2] + 1, 'Dawn'],
        [4, positions[3], 'Scene break 1'],
        [5, positions[4] + 3, 'Chapter IV'],
        [6, positions[5], 'Scene 7 Dusk'],
      ]);
    }
  }
});

/** Publication uses these same ordinal positions when the author chooses individual scenes. */
it('skips private opening mappings after comments but retains a first scene containing a clock time', () => {
  for (const text of [
    '\uFEFF <!-- note -->\r\n---\n# metadata\rsecret: hidden\r\n...\nFirst\n***\rLast',
    '---\nAt 8:30, they met.\n---\nLast',
  ]) {
    const scenes = sceneRanges(text).map(({ start, end }) => text.slice(start, end));
    expect(scenes).toEqual([text.includes('hidden') ? 'First' : 'At 8:30, they met.', 'Last']);
  }
});

/** Check both sides of every CRLF, lone CR and astral scalar, including cache invalidation. */
it('maps mixed raw line endings to CodeMirror positions and back', () => {
  for (const raw of ['\r\n😀\r\n\r\nİ\ne\u0301\rZ\r\n', 'same\nsize', 'sam\r\nsize', '']) {
    for (let at = 0; at <= raw.length; at++) {
      const expected = raw.slice(0, at).replace(/\r\n?/g, '\n').length;
      expect(editorOffset(raw, at)).toBe(expected);
      const middle = raw[at - 1] === '\r' && raw[at] === '\n';
      expect(sourceOffset(raw, expected)).toBe(at + Number(middle));
    }
    expect(sourceOffset(raw, raw.length + 1)).toBe(raw.length);
  }
});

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
