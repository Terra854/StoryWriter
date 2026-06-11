/**
 * Exercises the Keyboard shortcuts workflow through the desktop app. These tests protect the
 * user-visible shell behavior rather than isolated component details.
 */
import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';

/**
 * Covers the behavior where the app home keyboard shortcuts open app-shell surfaces.
 */
test('home keyboard shortcuts open app-shell surfaces', async ({ page }) => {
  await page.goto('/');

  await dispatchShortcut(page, 'k', { ctrlKey: true });
  await expect(page.getByPlaceholder('Type a command…')).toBeVisible();

  await page.keyboard.press('Escape');
  await dispatchShortcut(page, ',', { ctrlKey: true });
  await expect(page.getByRole('dialog', { name: 'Settings' })).toBeVisible();
});

async function dispatchShortcut(
  page: Page,
  key: string,
  init: { ctrlKey?: boolean; metaKey?: boolean; altKey?: boolean; shiftKey?: boolean },
) {
  await page.evaluate(
    ({ key, init }) => {
      window.dispatchEvent(
        new globalThis.KeyboardEvent('keydown', { key, bubbles: true, ...init }),
      );
    },
    { key, init },
  );
}
