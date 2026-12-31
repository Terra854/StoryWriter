/** Exercise the real planning dialog and revision handoff through a disposable offline bridge. */
import { expect, test, type Page } from '@playwright/test';
import { installReviewBridge } from './review-bridge';

/** No disk saves or model requests are necessary for this keyboard workflow. */
async function planFixture(page: Page) {
  await installReviewBridge(page);
  await page.goto('/');
  await page.evaluate(() => {
    type Args = { request?: { data: unknown; version: string; change: { item: unknown } } };
    const host = window as unknown as {
      __TAURI_INTERNALS__: { invoke: (name: string, args?: Args) => Promise<unknown> };
      planningWrites: string[];
    };
    const bridge = host.__TAURI_INTERNALS__,
      previous = bridge.invoke;
    const plan = { data: { overviews: [], series: [], tracks: [] } as unknown, version: 'a' };
    const review = { items: [] as unknown[], passes: [], planned_revisions: [], version: 'r' };
    host.planningWrites = [];
    bridge.invoke = async (name, args) => {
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
