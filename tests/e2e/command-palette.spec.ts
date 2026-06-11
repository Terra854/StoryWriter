/**
 * Exercises the Command palette workflow through the desktop app. These tests protect the
 * user-visible shell behavior rather than isolated component details.
 */
import { expect, test } from '@playwright/test';

/**
 * Covers the behavior where the app command palette opens from the homepage with home-safe commands.
 */
test('command palette opens from the homepage with home-safe commands', async ({ page }) => {
  await page.goto('/');

  await page.getByTitle('Command palette').click();
  await expect(page.getByPlaceholder('Type a command…')).toBeVisible();
  await expect(page.getByText('Open Project')).toBeVisible();
  await expect(page.getByText('Open Settings')).toBeVisible();
  await expect(
    page.getByText('Open a project before changing workspace panels.').first(),
  ).toBeVisible();

  await page.keyboard.press('Escape');
  await page.getByText('View', { exact: true }).click();
  await page.locator('.mbar-item', { hasText: 'Command palette…' }).click();
  await expect(page.getByPlaceholder('Type a command…')).toBeVisible();
  await expect(page.getByText('Continue the scene')).toHaveCount(0);
});
