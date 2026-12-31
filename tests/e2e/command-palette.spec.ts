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

/** The listbox tracks the active descendant without moving focus behind the backdrop. */
test('palette keeps the active result visible and returns focus on Escape', async ({ page }) => {
  await page.goto('/');
  const trigger = page.getByTitle('Command palette');
  await trigger.focus();
  await page.keyboard.press('Control+k');
  const search = page.getByRole('combobox', { name: 'Search commands' });
  await expect(search).toBeFocused();
  for (const key of ['End', 'Home']) {
    await page.keyboard.press(key);
    const option = page.getByRole('option', { selected: true });
    await expect(option).toBeInViewport({ ratio: 0.95 });
    await expect(search).toHaveAttribute(
      'aria-activedescendant',
      (await option.getAttribute('id')) ?? '',
    );
  }
  for (const key of ['Shift+Tab', 'Tab']) {
    await page.keyboard.press(key);
    await expect(search).toBeFocused();
  }
  await page.keyboard.press('Escape');
  await expect(trigger).toBeFocused();
});
