/**
 * Exercises the Keyboard shortcuts workflow through the desktop app. These tests protect the
 * user-visible shell behavior rather than isolated component details.
 */
import { expect, test } from '@playwright/test';

/**
 * Covers the behavior where the app home keyboard shortcuts open app-shell surfaces.
 */
test('home keyboard shortcuts open app-shell surfaces', async ({ page }) => {
  await page.goto('/');
  await page.getByTitle('Command palette').waitFor();

  await page.keyboard.press('Control+k');
  await expect(page.getByPlaceholder('Type a command…')).toBeVisible();

  await page.keyboard.press('Escape');
  await page.keyboard.press('Control+,');
  const settings = page.getByRole('dialog', { name: 'Settings' });
  await expect(settings).toBeVisible();
  await settings.getByRole('button', { name: 'AI', exact: true }).click();
  const add = settings.getByRole('button', { name: 'Add profile' });
  await add.click();
  const name = settings.getByRole('textbox', { name: 'Profile name' });
  await expect(name).toBeFocused();
  await page.keyboard.press('Control+k');
  await expect(page.getByRole('dialog', { name: 'Command palette' })).toHaveCount(0);
  await page.keyboard.press('Escape');
  await expect(name).toHaveCount(0);
  await expect(add).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(settings).toHaveCount(0);
});

/** A real key sequence and the Help menu must select the same Settings page. */
test('Home exposes keyboard shortcuts and the offline guide from Help', async ({ page }) => {
  await page.goto('/');
  await page.getByTitle('Command palette').waitFor();
  await page.keyboard.press('Control+/');
  const settings = page.getByRole('dialog', { name: 'Settings' });
  await expect(settings).toContainText('Shortcuts are read-only');
  await expect(page.getByRole('textbox', { name: 'Search settings' })).toBeFocused();
  await page.keyboard.press('Control+k');
  await expect(page.getByRole('dialog', { name: 'Command palette' })).toHaveCount(0);
  await page.keyboard.press('Escape');
  const help = page.getByText('Help', { exact: true });
  await help.click();
  await page.getByText('Keyboard shortcuts', { exact: true }).click();
  await expect(settings).toContainText('Shortcuts are read-only');
  await page.keyboard.press('Escape');
  await help.click();
  await page.getByText('Getting started', { exact: true }).click();
  const guide = page.getByRole('dialog', { name: 'Getting started' });
  await expect(guide).toContainText('Make a backup');
  await expect(guide).toContainText('Plan the story');
  await page.keyboard.press('Escape');
  await expect(guide).toHaveCount(0);
});
