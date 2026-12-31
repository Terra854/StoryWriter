/** Exercise selective milestone restoration in the real shell with synthetic saved chapters. */
import { expect, test, type Page } from '@playwright/test';
import { installReviewBridge } from './review-bridge';

/** Simulate an external edit only between staging and final acceptance, when requested. */
async function stageMilestone(page: Page, changedOnAccept: boolean) {
  await installReviewBridge(page);
  await page.goto('/');
  await page.evaluate((stale) => {
    const desktop = window as unknown as {
      milestoneInspections: number;
      __TAURI_INTERNALS__: {
        invoke: (command: string, args?: { request?: { action: string } }) => Promise<unknown>;
      };
    };
    desktop.milestoneInspections = 0;
    const invoke = desktop.__TAURI_INTERNALS__.invoke;
    desktop.__TAURI_INTERNALS__.invoke = async (command, args) => {
      if (command === 'get_workspace_summary' || command === 'save_workspace_open_tabs') {
        return { ...((await invoke(command, args)) as object), resolved_root: '/offline/project' };
      }
      if (command !== 'manuscript_milestones') return invoke(command, args);
      switch (args?.request?.action) {
        case 'list':
          return {
            milestones: [
              {
                id: 'source',
                name: 'First draft',
                created_at: '2026-12-26T00:00:00Z',
                chapter_count: 1,
                word_count: 4,
                story_name: 'Draft',
              },
            ],
            damaged: 0,
          };
        case 'compare':
          return {
            token: 'verified',
            chapters: [
              {
                id: 'chapter',
                title: 'Opening',
                old_title: 'Earlier',
                old_position: 1,
                position: 1,
                change: 'changed',
                renamed: true,
                reordered: false,
                text_changed: true,
              },
            ],
          };
        case 'inspect':
          desktop.milestoneInspections++;
          if (stale && desktop.milestoneInspections === 3) throw new Error('External change');
          return {
            token: 'verified',
            before: {
              id: 'chapter',
              title: 'Earlier',
              content: 'The bell tolled once.',
              disk_version: 'historical',
              saved_at: null,
            },
            after: {
              id: 'chapter',
              title: 'Opening',
              content: 'The bell rang quickly.',
              disk_version: 'initial',
              saved_at: null,
            },
            diff: '-The bell tolled once.\n+The bell rang quickly.',
          };
        default:
          throw new Error('Unexpected milestone request');
      }
    };
  }, changedOnAccept);
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  const editor = page.locator('.cm-content').first();
  await expect(editor).toHaveText('The bell rang quickly.');
  await page.getByRole('menuitem', { name: 'Story', exact: true }).press('Enter');
  await page.locator('.mbar-item').filter({ hasText: 'Manuscript milestones' }).press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Manuscript milestones' });
  await dialog.getByRole('button', { name: 'Compare', exact: true }).press('Enter');
  await dialog.getByRole('button', { name: /Opening/ }).press('Enter');
  await expect(dialog.getByLabel('Text changes')).toContainText('The bell tolled once.');
  await dialog.getByRole('button', { name: 'Stage chapter restore' }).press('Enter');
  await expect(dialog).not.toBeVisible();
  await expect(editor.locator('.cm-ai-diff-insert')).toContainText('tolled once');
  await editor.getByRole('button', { name: 'Accept', exact: true }).press('Enter');
  await expect(editor.locator('.cm-ai-diff-widget')).toHaveCount(0);
  // Inspect, stage and accept each require an independent check. None may write to disk.
  const audit = await page.evaluate(() => {
    const desktop = window as unknown as { milestoneInspections: number; reviewCommands: string[] };
    return { reads: desktop.milestoneInspections, commands: desktop.reviewCommands };
  });
  expect(audit.reads).toBe(3);
  expect(audit.commands).not.toContain('edit_manuscript_text');
  return editor;
}

test('a reviewed milestone restores only the active chapter text as an undoable draft', async ({
  page,
}) => {
  const editor = await stageMilestone(page, false);
  await expect(editor).toHaveText('The bell tolled once.');
  await editor.focus();
  await page.keyboard.press('Control+z');
  await expect(editor).toHaveText('The bell rang quickly.');
});

test('a stale milestone approval leaves the draft untouched', async ({ page }) => {
  const editor = await stageMilestone(page, true);
  await expect(editor).toHaveText('The bell rang quickly.');
  await expect(
    page.getByText('The chapter or milestone changed. Compare again before restoring.'),
  ).toBeVisible();
});
