/** Long sessions must preserve live undo while bounding dormant source text. */
import { expect, it } from 'vitest';
import { pruneHistory } from './editor-state-cache';

it('bounds two 80-chapter cycles independently of the protected tab size', () => {
  const live = new Set(['project:active', 'project:dirty']);
  const cache = new Map([...live].map((k) => [k, { doc: 'x'.repeat(2100000) }]));
  for (let cycle = 0; cycle < 2; cycle++) {
    for (let i = 0; i < 80; i++) {
      cache.set('other:' + i, { doc: 'x'.repeat(cycle ? 250000 : 1) });
      pruneHistory(cache, live);
      expect(cache.size).toBeLessThanOrEqual(14);
      const closed = [...cache].filter(([key]) => !live.has(key));
      expect(closed.reduce((sum, [, s]) => sum + s.doc.length, 0)).toBeLessThanOrEqual(2000000);
    }
    expect([...live].every((k) => cache.has(k))).toBe(true);
    expect(cache.has('other:79')).toBe(true);
    expect(cache.has('other:0')).toBe(false);
  }
  pruneHistory(cache, new Set());
  expect(cache.size).toBe(8);
});
