/** Reopen a long manuscript in the real editor without using an author project or a live model. */
import { expect, test, type Page } from '@playwright/test';
import { installReviewBridge } from './review-bridge';

/** All chapters share a synthetic project identity. A different root simulates a restored copy. */
async function open(page: Page, root: string) {
  await page.goto('/');
  await page.evaluate((root) => {
    const host = window as unknown as {
      __TAURI_INTERNALS__: {
        invoke: (name: string, args?: { documentId?: string }) => Promise<unknown>;
      };
    };
    const invoke = host.__TAURI_INTERNALS__.invoke;
    const chapter = {
      story_id: 'story',
      document_id: 'chapter',
      title: 'Opening',
      content: Array.from(
        { length: 160 },
        (_, i) => 'Line ' + (i + 1) + ' along the winter road.',
      ).join('\r\n'),
      word_count: 960,
      scene_count: 1,
      last_saved_at: null,
      disk_version: 'original',
    };
    const second = {
      ...chapter,
      document_id: 'second',
      title: 'Second',
      content: 'A different opening.',
      disk_version: 'second-version',
    };
    host.__TAURI_INTERNALS__.invoke = async (name, args) => {
      if (name === 'get_workspace_summary' || name === 'save_workspace_open_tabs') {
        return {
          ...((await invoke(name, args)) as object),
          resolved_root: root,
          documents: [chapter, second].map((row, index) => ({
            ...row,
            id: row.document_id,
            kind: 'chapter',
            display_order: index,
            status: 'draft',
          })),
        };
      }
      if (
        name === 'read_active_document' ||
        name === 'read_project_document' ||
        name === 'focus_project_document'
      )
        return args?.documentId === 'second' ? second : chapter;
      return invoke(name, args);
    };
  }, root);
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await expect(page.locator('.cm-content').first()).toContainText('winter road');
}

test('the active document remembers its own selection and paper scroll without carrying them into a copied project', async ({
  page,
}) => {
  await installReviewBridge(page);
  const root = '/private/draft';
  await open(page, root);
  const editor = page.locator('.cm-content').first();
  const scroll = () =>
    page
      .locator('.paper-wrap')
      .first()
      .evaluate((e) => e.scrollTop);
  const selection = () => page.evaluate(() => window.getSelection()?.toString());
  // Reading the editor DOM selection requires focus. A regular programmatic focus scrolls
  // the contenteditable host's top into view, independently of CodeMirror's selected range.
  const focus = () =>
    editor.evaluate((element: HTMLElement) => element.focus({ preventScroll: true }));
  await focus();
  await page.keyboard.press('Control+End');
  await page.keyboard.press('Shift+Home');
  await expect.poll(selection).toBe('Line 160 along the winter road.');
  await expect.poll(scroll).toBeGreaterThan(1000);
  const top = await scroll();
  await page.getByRole('button', { name: 'Open Second', exact: true }).first().press('Enter');
  await expect(editor).toContainText('A different opening.');
  await expect.poll(scroll).toBe(0);
  await page.getByRole('button', { name: 'Open Opening', exact: true }).first().press('Enter');
  await expect.poll(async () => Math.abs((await scroll()) - top)).toBeLessThan(80);
  await focus();
  await expect.poll(selection).toBe('Line 160 along the winter road.');
  await open(page, root);
  await expect.poll(async () => Math.abs((await scroll()) - top)).toBeLessThan(80);
  await focus();
  await expect.poll(selection).toBe('Line 160 along the winter road.');
  const stored = await page.evaluate(() => localStorage.getItem('storywriter.editor.positions.v1'));
  expect(stored).not.toContain(root);
  expect(stored).not.toContain('winter road');
  await open(page, '/restored/copy');
  await focus();
  await expect.poll(scroll).toBe(0);
  await expect.poll(selection).toBe('');
  const writes = await page.evaluate(
    () => (window as unknown as { reviewCommands: string[] }).reviewCommands,
  );
  expect(writes).not.toContain('edit_manuscript_text');
});
