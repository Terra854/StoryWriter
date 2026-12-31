/**
 * Exercises the Accessibility basics workflow through the desktop app. These tests protect the
 * user-visible shell behavior rather than isolated component details.
 */
import { expect, test } from '@playwright/test';

/**
 * Covers the behavior where the app homepage command palette exposes accessible keyboard search.
 */
test('homepage command palette exposes accessible keyboard search', async ({ page }) => {
  await page.goto('/');

  await page.getByTitle('Command palette').click();
  await expect(page.getByRole('dialog', { name: 'Command palette' })).toBeVisible();
  await expect(page.getByRole('combobox', { name: 'Search commands' })).toBeFocused();

  await page.getByRole('combobox', { name: 'Search commands' }).fill('accessibility');
  await expect(page.getByRole('option', { name: /Accessibility Basics/i })).toBeVisible();

  await page.keyboard.press('Enter');
  const guide = page.getByRole('dialog', { name: 'Accessibility basics' });
  await expect(guide).toContainText('manual checks');
  await expect(guide).not.toContainText(/\d+ pass|\d+ warning|\d+ failure/i);
  await page.keyboard.press('Escape');
  await expect(guide).toHaveCount(0);
});
