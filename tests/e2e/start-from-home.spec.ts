/**
 * Exercises the Start from home workflow through the desktop app. These tests protect the
 * user-visible shell behavior rather than isolated component details.
 */
import { expect, test } from '@playwright/test';
import { installReviewBridge } from './review-bridge';

/**
 * Covers the behavior where the app home screen starts from real actions and no sample projects.
 */
test('home screen starts from real actions and no sample projects', async ({ page }) => {
  await page.goto('/');

  await expect(page.locator('.home-mark-name')).toHaveText('StoryWriter');
  await expect(page.getByText('Create or open a project')).toBeVisible();
  await expect(page.getByRole('button', { name: 'New project' })).toBeVisible();
  await expect(page.getByRole('button', { name: /Open/i }).first()).toBeVisible();
  await expect(page.getByRole('button', { name: /Clone/i })).toBeDisabled();
  await expect(page.getByText('The Sun Shard Chronicles')).toHaveCount(0);
  await expect(page.getByText('Marisol')).toHaveCount(0);
  await expect(page.locator('.traffic .dot')).toHaveCount(0);
});

test('startup retries restore recents and close protection without losing a draft', async ({ page }) => {
  await installReviewBridge(page, 'startup');
  await page.goto('/');
  const retry = page.getByRole('button', { name: 'Retry close protection' });
  await expect(retry).toBeVisible();
  await expect(page.getByText(/Could not load recent projects/)).toBeVisible();
  await expect(page.locator('body')).not.toContainText('canary');
  await page.evaluate(() => window.sessionStorage.setItem('recentsReady', 'yes'));
  await page.getByRole('button', { name: 'Retry recent projects' }).click();
  await page.getByRole('button', { name: /^Continue writing/ }).click();
  const editor = page.locator('.cm-content').first();
  await editor.focus();
  await page.keyboard.press('Control+End');
  await page.keyboard.type(' Private test draft.');
  await expect(retry).toBeVisible();
  await page.evaluate(() => window.sessionStorage.setItem('closeReady', 'yes'));
  await retry.click();
  await expect(retry).toHaveCount(0);
  await expect(editor).toContainText('Private test draft.');

  const help = page.getByRole('menuitem', { name: 'Help', exact: true });
  await help.press('Enter');
  await page.getByRole('menuitem', { name: /Report an issue/ }).press('Enter');
  const report = page.getByRole('textbox', { name: 'Support summary' });
  await expect(report).toBeVisible();
  await expect(report).not.toHaveValue(/canary|Private test draft|offline\/project|Review project/);
  await page.keyboard.press('Escape');
  await expect(help).toBeFocused();
  await expect(editor).toContainText('Private test draft.');
});
