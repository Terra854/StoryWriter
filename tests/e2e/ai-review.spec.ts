/** Drives the real workspace and review controls against an isolated in-memory desktop bridge. */
import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';

import { installReviewBridge } from './review-bridge';

/** Use native keyboard activation, including disabled states and focus restoration. */
async function activate(page: Page, name: string) {
  const button = page.getByRole('button', { name, exact: true });
  await expect(button).toBeEnabled();
  await button.focus();
  await page.keyboard.press('Enter');
}

/** Each request needs a fresh visible destination and approval. */
async function submit(page: Page) {
  await page.getByLabel('Ask assistant').fill('Edit the bell phrase.');
  await activate(page, 'Ask');
  const dialog = page.getByRole('dialog', { name: 'Review AI request' });
  await expect(dialog).toContainText('http://offline.test/v1');
  await expect(dialog).toContainText('Private notes');
  await expect(dialog).toContainText('outside scope');
  await activate(page, 'Approve and send');
  await expect(dialog).not.toBeVisible();
}

/** The offline bridge never invokes a real model or writes an author document. */
async function stagedReview(page: Page, scenario: 'partial' | 'repeat') {
  await installReviewBridge(page, scenario);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await activate(page, 'Open Assistant');
  await submit(page);
  await expect(page.getByRole('region', { name: 'Joined text preview' })).toBeVisible();
  return page.locator('.cm-content').first();
}

test('accepting the first change leaves the shifted second change pending and undoable', async ({
  page,
}) => {
  const editor = await stagedReview(page, 'partial');
  await expect(page.getByRole('button', { name: 'Reject all' })).toBeVisible();
  await activate(page, 'Accept change 1');
  await expect(editor.locator('.cm-ai-diff-delete')).toHaveText('rang quickly');
  await expect(editor).toContainText('The chime rang quickly');
  await editor.getByRole('button', { name: 'Reject', exact: true }).click();
  await expect(editor.locator('.cm-ai-diff-widget')).toHaveCount(0);
  await expect(editor).toHaveText('The chime rang quickly.');
  await page.keyboard.press('Control+z');
  await expect(editor).toHaveText('The bell rang quickly.');
});

test('rejecting one change neither edits the draft nor rejects its independent neighbor', async ({
  page,
}) => {
  const editor = await stagedReview(page, 'partial');
  await editor.getByRole('button', { name: 'Reject change 1' }).click();
  await expect(editor.locator('.cm-ai-diff-delete')).toHaveText('rang quickly');
  await activate(page, 'Accept');
  await expect(editor).toHaveText('The bell tolled once.');
  await page.keyboard.press('Control+s');
  await expect
    .poll(() =>
      page.evaluate(() => (window as typeof window & { reviewCommands: string[] }).reviewCommands),
    )
    .toContain('attributed-save');
});

test('repeated neighboring action requires an explicit decision and can be kept', async ({
  page,
}) => {
  const editor = await stagedReview(page, 'repeat');
  const joined = page.getByRole('region', { name: 'Joined text preview' });
  await expect(joined.getByRole('alert')).toContainText('mara shook her head');
  await activate(page, 'Accept');
  await expect(joined).toBeVisible();
  await activate(page, 'Accept all as shown');
  await expect(editor.locator('.cm-line')).toHaveText([
    'The bell tolled once. Mara shook her head.',
    'Mara shook her head.',
  ]);
});

test('keyboard preview, Stop, review, reject and recover an unsaved edit', async ({ page }) => {
  await installReviewBridge(page);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await activate(page, 'Open Assistant');
  const editor = page.locator('.cm-content').first();
  const commands = () =>
    page.evaluate(() => (window as typeof window & { reviewCommands: string[] }).reviewCommands);
  await submit(page);
  await expect.poll(commands).toContain('ask_assistant_chat_with_progress');
  await activate(page, 'Stop');
  await expect.poll(commands).toContain('cancel_ai_operation');
  await expect(page.getByRole('button', { name: 'Accept', exact: true })).toHaveCount(0);
  await expect(editor).toContainText('The bell rang quickly.');
  await submit(page);
  const joined = page.getByRole('region', { name: 'Joined text preview' });
  await expect(joined).toContainText('The bell tolled once..');
  await activate(page, 'Preview correction');
  await expect(joined).toContainText('The bell tolled once.');
  await expect(joined).not.toContainText('once..');
  expect((await commands()).filter((c) => c === 'ask_assistant_chat_with_progress')).toHaveLength(
    2,
  );
  await page.locator('.ai-staged-edit-bar').getByRole('button', { name: 'Reject' }).press('Enter');
  await expect(editor).toContainText('The bell rang quickly.');
  await expect(editor).toBeFocused();
  expect(await commands()).not.toContain('edit_manuscript_text');
  await submit(page);
  await activate(page, 'Accept');
  await expect(editor).toContainText('The bell tolled once.');
  await page.keyboard.press('Control+s');
  await expect.poll(commands).toContain('attributed-save');
  await expect.poll(commands).toContain('recovered-approved-edit');
  await expect(page.getByText(/Unable to save this draft/).first()).toBeVisible();
  await expect(editor).toContainText('The bell tolled once.');
  await page.keyboard.press('Control+s');
  await expect
    .poll(async () => (await commands()).filter((c) => c === 'edit_manuscript_text').length)
    .toBe(2);
  await expect(editor).toContainText('The bell tolled once.');
});
