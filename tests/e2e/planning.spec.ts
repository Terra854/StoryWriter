/** Exercise the real planning dialog and revision handoff through a disposable offline bridge. */
import { expect, test, type Page } from '@playwright/test';
import { installReviewBridge } from './review-bridge';

/** No disk saves or model requests are necessary for this keyboard workflow. */
async function planFixture(page: Page) {
  await installReviewBridge(page);
  await page.goto('/');
  await page.evaluate(() => {
    type Args = {
      request?: { data: unknown; version: string; change: { item: unknown }; action?: string };
    };
    const host = window as unknown as {
      __TAURI_INTERNALS__: { invoke: (name: string, args?: Args) => Promise<unknown> };
      planningWrites: string[];
      batchActions: string[];
    };
    const bridge = host.__TAURI_INTERNALS__,
      previous = bridge.invoke;
    const plan = { data: { overviews: [], series: [], tracks: [] } as unknown, version: 'a' };
    const review = { items: [] as unknown[], passes: [], planned_revisions: [], version: 'r' };
    host.planningWrites = [];
    host.batchActions = [];
    bridge.invoke = async (name, args) => {
      // The same IPC name serves read-only receipt lookup on open and Save All writes.
      if (name === 'save_batch') host.batchActions.push(args?.request?.action ?? 'unknown');
      if (name === 'read_planning') return globalThis.structuredClone(plan);
      if (name === 'read_storyboard')
        return {
          omissions: [],
          chapters: [{ id: 'chapter', title: 'Opening', version: 'initial' }],
          cards: [
            {
              story_id: 'story',
              chapter_id: 'chapter',
              version: 'initial',
              chapter_title: 'Opening',
              index: 0,
              scene_id: 'first',
              state: 'written',
              label: 'The bell',
              plan: { title: 'The bell', year: 9 },
              words: 4,
              start: 0,
              end: 22,
            },
          ],
        };
      if (name === 'read_editorial') return globalThis.structuredClone(review);
      if (name === 'save_planning') {
        if (!args?.request || args.request.version !== plan.version) throw Error('stale');
        plan.data = args.request.data;
        plan.version += 'a';
        host.planningWrites.push(name);
        return globalThis.structuredClone(plan);
      }
      if (name === 'update_editorial') {
        if (args?.request?.version !== review.version) throw Error('stale');
        review.items.push(args.request.change.item);
        review.version += 'r';
        host.planningWrites.push(name);
        return globalThis.structuredClone(review);
      }
      return previous(name, args);
    };
  });
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await expect(page.locator('.cm-content').first()).toHaveText('The bell rang quickly.');
}

/** Linked work survives reopening. Navigation cannot silently discard an unfinished form. */
test('plan a private promise and hand it to revision by keyboard', async ({ page }) => {
  await planFixture(page);
  const open = page.getByRole('button', { name: 'Narrative planning', exact: true });
  await open.press('Enter');
  const panel = page.getByRole('dialog', { name: 'Narrative planning' });
  const press = (name: string) =>
    panel.getByRole('button', { name, exact: true }).first().press('Enter');
  await press('New thread');
  await panel.getByLabel('Thread title', { exact: true }).fill('Return the bell');
  await press('Storyboard');
  await press('Keep editing');
  await press('Add beat');
  await panel.getByLabel('Beat title', { exact: true }).fill('The first chime');
  await panel.getByRole('combobox', { name: 'Scene', exact: true }).selectOption({ index: 1 });
  await press('Link scene');
  await press('Save thread');
  await press('Create revision task');
  await press('Save revision task');
  await expect(panel).toContainText('Revision task saved');
  await press('Storyboard');
  await expect(panel).toContainText('The bell');
  await press('Insights');
  await expect(panel).toContainText('Narrative coverage');
  await press('Series & readers');
  await expect(panel).toContainText('New series');
  await page.keyboard.press('Escape');
  await expect(panel).toBeHidden();
  await open.press('Enter');
  await expect(panel).toContainText('Return the bell');
  expect(
    await page.evaluate(() => (window as unknown as { planningWrites: string[] }).planningWrites),
  ).toEqual(['save_planning', 'update_editorial']);
  await expect(page.locator('.cm-content').first()).toHaveText('The bell rang quickly.');
});

/** Keep a dirty manual-save chapter underneath planning to catch unintended writes.
 * The bridge counts actual IPC calls, including failed save attempts. */
test('planning owns shortcuts and nested focus while a chapter is dirty', async ({ page }) => {
  await planFixture(page);
  const editor = page.locator('.cm-content').first();
  await editor.focus();
  await page.keyboard.press('End');
  await page.keyboard.press('Control+k');
  const commands = page.getByRole('combobox', { name: 'Search commands' });
  await expect(commands).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await expect(commands).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(editor).toBeFocused();
  await page.keyboard.type(' Draft');
  await expect(editor).toHaveText('The bell rang quickly. Draft');
  await page.getByRole('button', { name: 'Narrative planning', exact: true }).press('Enter');
  const panel = page.getByRole('dialog', { name: 'Narrative planning' });
  await panel.getByRole('button', { name: 'New thread', exact: true }).press('Enter');
  const title = panel.getByLabel('Thread title', { exact: true });
  await title.fill('Return the bell');
  await title.press('Control+s');
  await expect(panel).toContainText('Manuscript shortcuts are paused');
  for (const key of [
    'Control+Shift+s',
    'Control+k',
    'Control+,',
    'Control+.',
    'Control+Enter',
    'Control+Shift+f',
  ]) {
    await title.press(key);
    await expect(title).toBeFocused();
  }
  await expect(page.locator('.app.focus-mode')).toHaveCount(0);
  await expect(page.locator('.palette, .settings-modal')).toHaveCount(0);
  await expect(title).toHaveValue('Return the bell');
  await title.press('Escape');
  const keep = panel.getByRole('button', { name: 'Keep editing' });
  await expect(keep).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await expect(panel.getByRole('button', { name: 'Discard changes', exact: true })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(keep).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(title).toHaveValue('Return the bell');
  const { calls, batchActions } = await page.evaluate(() => {
    const host = window as unknown as {
      reviewCommands: string[];
      planningWrites: string[];
      batchActions: string[];
    };
    return {
      calls: [...host.reviewCommands, ...host.planningWrites],
      batchActions: host.batchActions,
    };
  });
  expect(batchActions.filter((action) => action !== 'list')).toEqual([]);
  expect(
    calls.filter((name) =>
      [
        'edit_manuscript_text',
        'save_planning',
        'prepare_ai_operation',
        'update_editorial',
      ].includes(name),
    ),
  ).toEqual([]);
  await expect(editor).toHaveText('The bell rang quickly. Draft');
});
