/**
 * Exercises the Settings management workflow through the desktop app. These tests protect the
 * user-visible shell behavior rather than isolated component details.
 */
import { expect, test } from '@playwright/test';

/**
 * Covers the behavior where the app settings open from the homepage and apply appearance preferences.
 */
test('settings open from the homepage and apply appearance preferences', async ({ page }) => {
  await page.goto('/');

  await page.getByTitle('Settings').click();
  await page.getByRole('button', { name: 'Appearance' }).click();
  await page.getByRole('button', { name: 'Compact' }).click();

  await expect(page.locator('.settings-modal')).toBeVisible();
  await expect
    .poll(() =>
      page.evaluate(() =>
        window.getComputedStyle(document.documentElement).getPropertyValue('--tab-h').trim(),
      ),
    )
    .toBe('30px');
});
