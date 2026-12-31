/** Exercise keyboard placement and reviewed undo in the real shell, using only synthetic IPC. */
import { expect, test, type Page } from '@playwright/test';
import { installReviewBridge } from './review-bridge';

/** Model the native chapter guard, preview and history contracts in memory. */
async function openBoard(page: Page) {
  await installReviewBridge(page);
  await page.goto('/');
  await page.evaluate(() => {
    type Args = {
      request?: {
        guards: { id: string; version: string }[];
        action: { kind: string; index?: number; to?: number; group?: string };
      };
      token?: string | null;
    };
    const host = window as unknown as {
      __TAURI_INTERNALS__: { invoke: (name: string, args?: Args) => Promise<unknown> };
      boardCalls: string[];
    };
    const previous = host.__TAURI_INTERNALS__.invoke;
    host.boardCalls = [];
    let moved = false;
    const version = () => (moved ? 'after' : 'initial');
    const rows = [
      { id: 'bell', plan: { title: 'The bell', year: 40 }, text: 'The bell rang.' },
      { id: 'arrival', plan: { title: 'Arrival', year: 20 }, text: 'Mara arrived.' },
    ];
    const ordered = (reverse: boolean) => (reverse ? [rows[1], rows[0]] : rows);
    const body = (reverse: boolean) =>
      ordered(reverse)
        .map((r) => r.text)
        .join('\n***\n');
    const records = (reverse: boolean) =>
      ordered(reverse).map(({ id, plan }, index) => ({ id, plan, index, prefix: '' }));
    const document = () => ({
      document_id: 'chapter',
      story_id: 'story',
      title: 'Opening',
      content: body(moved),
      disk_version: version(),
      word_count: 5,
      scene_count: 2,
      last_saved_at: null,
    });
    const workspace = async () => ({
      ...((await previous('get_workspace_summary')) as object),
      resolved_root: '/offline/project',
      documents: [
        { ...document(), id: 'chapter', kind: 'chapter', status: 'draft', display_order: 1 },
      ],
    });
    host.__TAURI_INTERNALS__.invoke = async (name, args) => {
      if (name === 'get_workspace_summary' || name === 'save_workspace_open_tabs')
        return workspace();
      if (name === 'read_active_document' || name === 'read_project_document') return document();
      if (name === 'read_planning')
        return { version: 'one', data: { tracks: [], overviews: [], series: [] } };
      if (name === 'read_editorial')
        return { version: 'one', items: [], passes: [], planned_revisions: [] };
      if (name === 'read_storyboard')
        return {
          omissions: [],
          chapters: [{ id: 'chapter', title: 'Opening', version: version() }],
          cards: ordered(moved).map(({ id, plan, text }, index) => ({
            scene_id: id,
            story_id: 'story',
            chapter_id: 'chapter',
            chapter_title: 'Opening',
            index,
            version: version(),
            state: 'written',
            label: plan.title,
            plan,
            words: text.split(' ').length,
            start: body(moved).indexOf(text),
            end: body(moved).indexOf(text) + text.length,
          })),
        };
      if (name === 'read_scene_history')
        return {
          history: [
            {
              id: 'reversal',
              kind: 'move',
              owners: ['chapter'],
              versions: ['after'],
              created: 'today',
            },
          ],
        };
      if (name !== 'review_scene_change') return previous(name, args);
      const action = args?.request?.action;
      if (
        args?.request?.guards[0]?.version !== version() ||
        (!moved && (action?.kind !== 'move' || action.index !== 0 || action.to !== 1)) ||
        (moved && (action?.kind !== 'undo' || action.group !== 'reversal'))
      )
        throw Error('Unexpected scene operation');
      const token = 'review-' + version();
      if (args?.token == null) {
        host.boardCalls.push('review ' + action.kind);
        return {
          token,
          changes: [
            {
              id: 'chapter',
              title: 'Opening',
              before: body(moved),
              after: body(!moved),
              previous: records(moved),
              records: records(!moved),
            },
          ],
        };
      }
      if (args.token !== token) throw Error('Unreviewed change');
      host.boardCalls.push('apply ' + action.kind);
      moved = !moved;
      return { documents: [document()], workspace: await workspace() };
    };
  });
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await expect(page.locator('.cm-content').first()).toContainText('Mara arrived.');
  await page.getByRole('button', { name: 'Narrative planning', exact: true }).press('Enter');
  const panel = page.getByRole('dialog', { name: 'Narrative planning' });
  await panel.getByRole('button', { name: 'Storyboard', exact: true }).press('Enter');
  return panel;
}

test('preview a move by keyboard, keep its date and review the undo', async ({ page }) => {
  const panel = await openBoard(page);
  const manuscript = panel.getByRole('region', { name: 'Manuscript order' });
  const world = panel.getByRole('region', { name: 'World time' });
  const press = (name: string) =>
    panel.getByRole('button', { name, exact: true }).first().press('Enter');
  const audit = () =>
    page.evaluate(() => (window as unknown as { boardCalls: string[] }).boardCalls);
  await expect(manuscript.getByRole('article').first()).toContainText('The bell');
  await expect(world.getByRole('article').first()).toContainText('Arrival');
  await press('Move');
  await expect(panel.getByLabel('Destination chapter')).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(panel.getByLabel('Final position')).toHaveValue('2');
  await press('Review move');
  await expect(panel.getByText('Save scene change')).toBeEnabled();
  expect(await audit()).toEqual(['review move']);
  await press('Save scene change');
  await expect(manuscript.getByRole('article').first()).toContainText('Arrival');
  const moved = manuscript.getByRole('article').last();
  await expect(moved).toContainText('Year 40');
  await expect(moved.getByRole('button', { name: 'Open scene' })).toBeFocused();
  await press('Scene history');
  await press('Review undo');
  await expect(panel.getByText('Save scene change')).toBeEnabled();
  expect(await audit()).toEqual(['review move', 'apply move', 'review undo']);
  await press('Save scene change');
  await expect(manuscript.getByRole('article').first()).toContainText('The bell');
  await expect(world.getByRole('article').first()).toContainText('Arrival');
  expect(await audit()).toEqual(['review move', 'apply move', 'review undo', 'apply undo']);
  await press('Close planning');
  // Formatted mode renders the Markdown divider as a widget with no literal asterisks.
  const lines = page.locator('.cm-content').first().locator('.cm-line');
  await expect(lines).toHaveText(['The bell rang.', '', 'Mara arrived.']);
  await expect(lines.nth(1).locator('.cm-md-scene-break')).toHaveCount(1);
});
