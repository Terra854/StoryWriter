/** Exercise editorial navigation and private decisions in the real shell without disk or network. */
import { test, expect, type Page } from '@playwright/test';
import { installReviewBridge } from './review-bridge';

/** Use the ordinary offline editor bridge. Only the notebook is held in this temporary map. */
async function openEditor(page: Page) {
  await installReviewBridge(page);
  await page.goto('/');
  await page.evaluate(() => {
    type Values = Record<string, unknown>;
    const host = window as unknown as {
      __TAURI_INTERNALS__: {
        invoke: (
          name: string,
          args?: { request?: { version: string; change: Values } },
        ) => Promise<unknown>;
      };
      reviewCommands: string[];
    };
    const bridge = host.__TAURI_INTERNALS__,
      previous = bridge.invoke;
    const data = {
      version: '0',
      items: [] as Values[],
      passes: [] as Values[],
      planned_revisions: [],
      planned_warning: null,
    };
    bridge.invoke = async (name, args) => {
      if (name === 'read_editorial') return globalThis.structuredClone(data);
      if (name === 'validate_story_evidence')
        return {
          dependencies_current: true,
          results: [{ status: 'current', anchor: data.items[0]?.anchor }],
        };
      if (name !== 'update_editorial') return previous(name, args);
      host.reviewCommands.push(name);
      if (!args?.request || args.request.version !== data.version) throw Error('stale version');
      const change = args.request.change;
      data.version = String(Number(data.version) + 1);
      const id = data.version;
      if (change.action === 'save_pass') data.passes.push({ ...(change.pass as Values), id });
      else if (change.action === 'save_item') {
        const item = change.item as Values,
          target = change.target as Values;
        if (target) {
          const bytes = new globalThis.TextEncoder().encode('The bell rang quickly.');
          const digest = await globalThis.crypto.subtle.digest('SHA-256', bytes);
          const version = Array.from(new Uint8Array(digest), (b) =>
            b.toString(16).padStart(2, '0'),
          ).join('');
          item.anchor = {
            source: {
              kind: 'manuscript',
              project_id: 'project',
              story_id: 'story',
              document_id: 'chapter',
            },
            field: 'body',
            version,
            start: target.start,
            end: target.end,
            quote: target.quote,
            title: 'Opening',
            before: '',
            after: '',
          };
        }
        data.items.push({ ...item, id });
      }
      return globalThis.structuredClone(data);
    };
  });
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  const editor = page.locator('.cm-content').first();
  await expect(editor).toHaveText('The bell rang quickly.');
  return editor;
}

test('private highlights survive panel changes and never enter prose or a model request', async ({
  page,
}) => {
  const editor = await openEditor(page);
  await editor.focus();
  await page.keyboard.press('Control+a');
  await page.getByRole('button', { name: 'Editorial workspace', exact: true }).press('Enter');
  const panel = page.getByRole('complementary', { name: 'Editorial workspace' });
  await panel.getByRole('button', { name: 'New annotation' }).press('Enter');
  await panel.getByLabel('Annotation type').selectOption('highlight');
  await panel.getByLabel('Title', { exact: true }).fill('Revisit this sound');
  await panel.getByLabel('Details', { exact: true }).fill('Private reader observation');
  await panel.getByRole('button', { name: 'Save annotation' }).press('Enter');
  await expect(editor.locator('.cm-editorial-highlight')).toHaveText('The bell rang quickly.');
  await panel.getByRole('button', { name: 'Passes', exact: true }).press('Enter');
  await panel.getByRole('button', { name: 'New pass' }).press('Enter');
  await panel.getByLabel('Pass name').fill('Sound pass');
  await panel.getByRole('button', { name: 'Save pass' }).press('Enter');
  await expect(panel.getByText('Sound pass', { exact: true }).first()).toBeVisible();
  await panel.getByLabel('Editorial view').selectOption('queue');
  await expect(panel.getByText('Revisit this sound', { exact: true }).first()).toBeVisible();
  await panel.getByRole('button', { name: 'Open annotation' }).press('Enter');
  await expect(panel).toContainText('Private reader observation');
  await editor.focus();
  await page.keyboard.press('Control+End');
  await page.keyboard.insertText(' Again.');
  await expect(editor.locator('.cm-editorial-highlight')).toHaveCount(0);
  await expect(editor).toHaveText('The bell rang quickly. Again.');
  const commands = await page.evaluate(
    () => (window as unknown as { reviewCommands: string[] }).reviewCommands,
  );
  expect(commands.filter((c) => c === 'update_editorial')).toHaveLength(2);
  expect(commands).not.toContain('prepare_ai_operation');
  expect(commands).not.toContain('edit_manuscript_text');
});

test('saving a suggestion as a task never accepts it or carries authority into the queue', async ({
  page,
}) => {
  const editor = await openEditor(page);
  await editor.focus();
  await page.keyboard.press('Control+End');
  await page.keyboard.press('Control+Enter');
  await page.getByRole('button', { name: 'Review request', exact: true }).press('Enter');
  await page.getByRole('button', { name: 'Approve and send' }).press('Enter');
  await page.getByRole('button', { name: 'Save as task' }).press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Save suggestion as task' });
  await expect(dialog).toContainText('Then silence.');
  await dialog.getByLabel('Review note').fill('Consider the ending');
  await dialog.getByRole('button', { name: 'Save task' }).press('Enter');
  const queue = page.getByRole('region', { name: 'Review queue' });
  await expect(queue.getByRole('button', { name: 'Open task' })).toBeVisible();
  await page
    .locator('.ai-staged-edit-bar')
    .getByRole('button', { name: 'Reject', exact: true })
    .press('Enter');
  await expect(editor).toHaveText('The bell rang quickly.');
  await queue.getByRole('button', { name: 'Open task' }).press('Enter');
  await expect(page.getByRole('complementary', { name: 'Editorial workspace' })).toContainText(
    'Consider the ending',
  );
  await expect(editor.locator('.cm-ai-diff-widget')).toHaveCount(0);
});
