/** Offline signals must cite untouched author text, even in a mixed-ending manuscript. */
import { expect, it } from 'vitest';
import { CraftIndex, type ChapterText, type CraftReport } from './craft-index';

const source: ChapterText = {
  projectId: 'project',
  storyId: 's',
  storyName: 'Story',
  documentId: 'one',
  title: 'Chapter',
  text: '',
  version: 'v',
};

/** Check both offsets and the context used to disambiguate repeated quotes. */
function expectOriginal(result: CraftReport, texts: Record<string, string>) {
  for (const finding of result.findings) {
    for (const { anchor } of finding.passages) {
      const raw = texts[anchor.source.document_id];
      expect(raw.slice(anchor.start, anchor.end)).toEqual(anchor.quote);
      expect(raw.slice(0, anchor.start).endsWith(anchor.before)).toBe(true);
      expect(raw.slice(anchor.end).startsWith(anchor.after)).toBe(true);
      expect(anchor.source).toMatchObject({
        project_id: 'project',
        story_id: 's',
        kind: 'manuscript',
      });
    }
  }
}

it('compares scene pace, quote share and dense paragraphs without leaking headers', () => {
  const text =
    '---\r\ntitle: Hidden\r\n---\r\n🌊 “We go.” I wait.\r\n\r\n***\n' + 'Slow '.repeat(120);
  const scan = new CraftIndex('');
  expect(scan.add({ ...source, text })).toMatchObject({ scenes: 2, words: 124 });
  const result = scan.report();
  expect(result.findings.filter((f) => f.kind === 'scene')).toHaveLength(2);
  expect(result.findings.find((f) => f.kind === 'scene')?.detail).toMatch(/50%/);
  expect(result.findings.some((f) => f.kind === 'density' && f.detail.includes('120'))).toBe(true);
  expectOriginal(result, { one: text });
});

it('tracks an exact topic and tentative setups only across later scenes', () => {
  const first =
    'I promise to return the compass.\r\n\r\nWe wait by the river.\nI swear to hide the lantern.';
  const second = 'The compass glowed. We wait by the river.';
  const scan = new CraftIndex('compass');
  scan.add({ ...source, text: first });
  const partial = scan.report();
  expect(partial.findings.find((f) => f.kind === 'thread')?.passages).toHaveLength(1);
  scan.add({ ...source, documentId: 'two', text: second });
  const report = scan.report();
  expect(report.findings.find((f) => f.kind === 'topic')?.passages).toHaveLength(2);
  expect(report.findings.filter((f) => f.kind === 'thread').map((f) => f.passages.length)).toEqual([
    2, 1,
  ]);
  expect(report.findings.some((f) => f.kind === 'repeat' && f.passages.length === 2)).toBe(true);
  expectOriginal(report, { one: first, two: second });
});

it('does not join phrases across scenes or count overlapping matches as refrains', () => {
  const scan = new CraftIndex('');
  scan.add({ ...source, text: 'Fog fog fog fog fog.\n---\nFog fog fog.' });
  expect(scan.report().findings.filter((f) => f.kind === 'repeat')).toHaveLength(0);
});

it('links directly to dialogue after a long opening and matches topics literally', () => {
  const text = 'Soft rain. '.repeat(21) + '“Will [A+B] be ready?”';
  const scan = new CraftIndex('[a+b]');
  scan.add({ ...source, text });
  const report = scan.report();
  expect(report.findings.find((f) => f.kind === 'topic')?.passages[0].anchor.quote).toBe('[A+B]');
  expect(report.findings.find((f) => f.kind === 'scene')?.passages[1].anchor.quote).toBe(
    '“Will [A+B] be ready?”',
  );
  expectOriginal(report, { one: text });
});

it('omits excessive scenes and lines without retaining a partial observation', () => {
  const scan = new CraftIndex('wind');
  expect(scan.add({ ...source, text: 'wind\n---\n'.repeat(4001) }).omission).toMatch(
    /4,000 scenes/,
  );
  expect(scan.add({ ...source, text: 'wind\n'.repeat(100000) }).omission).toMatch(/100,000 lines/);
  expect(scan.report().findings).toHaveLength(0);
});

it('counts a 200,000 word manuscript while bounding retained examples', () => {
  const scan = new CraftIndex('');
  const big = ('red blue green amber '.repeat(5000) + '\n---\n').repeat(10);
  expect(scan.add({ ...source, text: big })).toMatchObject({ scenes: 10, words: 200000 });
  const report = scan.report();
  expect(report.findings.every((f) => f.passages.length <= 2)).toBe(true);
  expect(report.findings.filter((f) => f.kind === 'scene')).toHaveLength(10);
}, 15000);
/** Persisted editorial anchors cannot split a CRLF even when the quote cap falls between units. */
it('ends a clipped observation before a Windows line break', () => {
  const index = new CraftIndex('');
  const text = 'x'.repeat(179) + '\r\nMore text';
  index.add({ ...source, text });
  const anchor = index.report().findings.find((f) => f.kind === 'scene')!.passages[0].anchor;
  expect(anchor.end).toBe(179);
  expect(anchor.after).toBe('\r\nMore text');
});
