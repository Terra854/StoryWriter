/** Opt-in paired scheduling probe for a minimal editor and the offline production shell. */
import { expect, type Page, type TestInfo } from '@playwright/test';
import { writeFile } from 'node:fs/promises';
import { traceScheduling, type Checkpoint, type KeySample } from './editor-scheduling-trace';

/** Keep synthetic text inside the page, including while verifying both save payloads. */
type Probe = typeof window & {
  __TAURI_INTERNALS__: {
    invoke: (
      command: string,
      args?: {
        action?: string;
        request?: { content: string };
        draft?: { content: string };
      },
    ) => Promise<unknown>;
  };
  readControl: () => string;
  checkpointOK: boolean;
  savedOK: boolean;
  controlOK: () => boolean;
  writes: Checkpoint[];
  sample: Promise<KeySample>;
  visibility: { time: number; state: string }[];
};

/** Serve the control from memory on the same origin without adding it to production dist. */
async function openControl(page: Page) {
  const { build } = await import('vite');
  const bundle = await build({
    configFile: false,
    logLevel: 'error',
    publicDir: false,
    build: {
      write: false,
      lib: {
        entry: 'tests/e2e/editor-scheduling-control.ts',
        name: 'EditorControl',
        formats: ['iife'],
      },
    },
  });
  const output = Array.isArray(bundle) ? bundle[0] : bundle;
  if (!('output' in output)) throw Error('The control must be built without watch mode');
  const chunk = output.output[0];
  await page.route('**/minimal.html', (route) =>
    route.fulfill({
      contentType: 'text/html',
      body: '<!doctype html><title>CodeMirror control</title><body></body>',
    }),
  );
  await page.goto('/minimal.html');
  await page.addScriptTag({ content: chunk.code });
}

/** Use the same real keyboard commands as the editor benchmark, leaving browser
 * scheduling alone between callbacks (no animated heartbeat, no polling timer). */
async function typeKey(page: Page) {
  await page.evaluate(() => {
    (window as Probe).sample = new Promise<KeySample>((resolve) => {
      document.addEventListener(
        'keydown',
        (event) => {
          const start = window.performance.now();
          const input = event.timeStamp;
          const visible = document.visibilityState === 'visible';
          const focused = document.hasFocus();
          window.requestAnimationFrame(() => {
            const first = window.performance.now();
            window.requestAnimationFrame(() =>
              resolve({
                input,
                start,
                first,
                second: window.performance.now(),
                visible,
                focused,
              }),
            );
          });
        },
        { capture: true, once: true },
      );
    });
  });
  await page.keyboard.press('a');
  return page.evaluate(() => (window as Probe).sample);
}

/** Compare exact unnormalized CRLF document bodies after typing. The bridge's returned
 * promise marks simulated completion only. It does not measure IPC or a disk write. */
async function observeBridge(page: Page, total: number) {
  await page.evaluate(async (total) => {
    const host = window as Probe;
    const bridge = host.__TAURI_INTERNALS__;
    const invoke = bridge.invoke;
    const source = (await invoke('read_active_document')) as { content: string };
    const expected = source.content + 'a'.repeat(total);
    host.controlOK = () => host.readControl() === expected;
    host.writes = [];
    host.visibility = [];
    document.addEventListener('visibilitychange', () => {
      host.visibility.push({ time: window.performance.now(), state: document.visibilityState });
    });
    bridge.invoke = async (command, args) => {
      if (command === 'edit_manuscript_text') {
        host.savedOK = args?.request?.content === expected;
        return {
          active_document: { ...source, content: args?.request?.content, disk_version: 'saved' },
        };
      }
      if (command !== 'recover_editor_draft' || args?.action !== 'write')
        return invoke(command, args);
      const start = window.performance.now();
      const result = await invoke(command, args);
      host.writes.push({ start, end: window.performance.now() });
      host.checkpointOK = args.draft?.content === expected;
      return result;
    };
  }, total);
}

/** Summarize each timing distribution independently so a slow second frame cannot
 * be mistaken for a slow key handler, even when the two maxima occur on different keys. */
function distribution(values: number[]) {
  values.sort((a, b) => a - b);
  return {
    p95: values[Math.ceil(values.length * 0.95) - 1],
    max: values[values.length - 1],
    over100: values.filter((v) => v > 100).length,
  };
}

/** Exercise the exact same 200k-word source at its final line, with optional CDP trace.
 * Trace recording is separate so the cost of profiling can itself be measured. */
export async function measureEditorScheduling(
  page: Page,
  mode: 'minimal' | 'standard' | 'editorial',
  info: TestInfo,
) {
  if (mode === 'minimal') await openControl(page);
  else {
    await page.goto('/');
    await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  }
  const editor = page.locator('.cm-content').first();
  await expect(editor).toContainText('winter ferry');
  if (mode !== 'minimal')
    await expect(editor.locator('.cm-entity-link[data-entry-id="entry0"]').first()).toHaveText(
      'brown dog',
    );
  if (mode === 'editorial') {
    await page.getByRole('button', { name: 'Editorial workspace', exact: true }).press('Enter');
    await expect(editor.locator('.cm-editorial-highlight')).toHaveText('winter ferry');
  }
  await editor.focus();
  await page.keyboard.press('Control+End');
  await expect(editor).not.toContainText('winter ferry');
  const requested = Number(process.env.STORYWRITER_EDITOR_KEYS);
  const count = Number.isInteger(requested) && requested > 0 && requested <= 1000 ? requested : 300;
  const warmup = 5;
  await observeBridge(page, count + warmup);
  const finish =
    process.env.STORYWRITER_EDITOR_SCHEDULING === 'trace' ? await traceScheduling(page) : undefined;
  const keys: KeySample[] = [];
  for (let i = 0; i < count + warmup; i++) {
    const sample = await typeKey(page);
    if (i >= warmup) keys.push(sample);
  }
  const { writes, visibility } = await page.evaluate(() => {
    const { writes, visibility } = window as Probe;
    return { writes, visibility };
  });
  const trace = await finish?.(keys, writes);
  if (trace) {
    expect(trace.mainTasks).toBeGreaterThan(0);
    expect(trace.presentations).toBeGreaterThan(0);
  }
  if (mode === 'minimal')
    expect(await page.evaluate(() => (window as Probe).controlOK())).toBe(true);
  else {
    // Wait for the actual idle checkpoint, then require the keyboard save to carry that
    // same document. Neither wait contributes to key or frame timing.
    await expect.poll(() => page.evaluate(() => (window as Probe).checkpointOK)).toBe(true);
    await page.keyboard.press('Control+s');
    await expect.poll(() => page.evaluate(() => (window as Probe).savedOK)).toBe(true);
  }
  const summary = {
    mode,
    run: info.repeatEachIndex + 1,
    count,
    profiled: !!trace,
    dispatch: distribution(keys.map((k) => k.start - k.input)),
    first: distribution(keys.map((k) => k.first - k.start)),
    gap: distribution(keys.map((k) => k.second - k.first)),
    total: distribution(keys.map((k) => k.second - k.start)),
    unfocused: keys.filter((k) => !k.focused || !k.visible).length,
    visibility,
    writes: writes.length,
    overlappingGaps: keys.filter(
      (k) =>
        k.second - k.first > 100 && writes.some((w) => w.start >= k.first && w.start < k.second),
    ).length,
  };
  console.log('SCHEDULING', JSON.stringify(summary));
  await writeFile(
    info.outputPath('scheduling.json'),
    JSON.stringify({ summary, keys, writes, trace }),
  );
}
