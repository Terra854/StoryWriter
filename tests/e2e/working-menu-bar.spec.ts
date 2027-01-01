/**
 * Exercises the Working menu bar workflow through the desktop app. These tests protect the
 * user-visible shell behavior rather than isolated component details.
 */
import { expect, test } from '@playwright/test';

/**
 * Covers the behavior where the app home menu exposes real workflows and disables unavailable commands with reasons.
 */
test('home menu exposes real workflows and disables unavailable commands with reasons', async ({
  page,
}) => {
  await page.goto('/');

  await page.getByText('File', { exact: true }).click();
  await expect(page.getByText('The Sun Shard Chronicles')).toHaveCount(0);

  await page.getByText('Open recent').hover();
  const emptyRecentMenuItem = page
    .locator('.mbar-submenu .mbar-item', { hasText: 'No recent projects' })
    .first();
  await expect(emptyRecentMenuItem).toBeVisible();
  await expect(emptyRecentMenuItem).toHaveAttribute('title', 'No recent projects are available.');

  // The menu keeps genuinely conditional entries and omits unsupported actions.
  await expect(page.locator('.mbar-item', { hasText: 'Clone from Git…' })).toHaveCount(0);
  await expect(page.locator('.mbar-item', { hasText: 'Restore project backup…' })).toBeVisible();
});
