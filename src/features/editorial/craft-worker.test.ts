/** Ensure the actual worker signs untouched text exactly like native evidence validation. */
// @vitest-environment node
import { createHash, webcrypto } from 'node:crypto';
import { expect, it, vi } from 'vitest';
import type { CraftReport } from './craft-index';
import type { Work } from './craft.worker';

it('preserves UTF-8 body versions and UTF-16 coordinates in the worker reply', async () => {
  const text = '🌊 The tide turned.\r\n---\nA signal.';
  const previous = globalThis.onmessage;
  try {
    vi.stubGlobal('crypto', webcrypto);
    await import('./craft.worker');
    const send = (data: Work) =>
      new Promise<unknown>((resolve) => {
        vi.stubGlobal('postMessage', resolve);
        globalThis.onmessage!.call(
          globalThis as unknown as Window,
          new globalThis.MessageEvent('message', { data }),
        );
      });
    expect(
      await send({
        chapter: {
          text,
          projectId: 'p',
          storyId: 's',
          storyName: 'Story',
          documentId: 'c',
          title: 'Chapter',
        },
        topic: 'signal',
      }),
    ).toMatchObject({ scenes: 2 });
    const report = (await send({ report: true })) as CraftReport;
    const anchor = report.findings[0].passages[0].anchor;
    expect(anchor.quote).toBe('signal');
    expect(anchor.start).toBe(text.indexOf('signal'));
    expect(anchor.version).toBe(createHash('sha256').update(text, 'utf8').digest('hex'));
  } finally {
    globalThis.onmessage = previous;
    vi.unstubAllGlobals();
  }
});
