/**
 * Exercises the Toasts and feedback workflow through the desktop app. These tests protect the
 * user-visible shell behavior rather than isolated component details.
 */
import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';

/**
 * Covers the behavior where the app home shortcuts surface unavailable-action feedback.
 */
test('home shortcuts surface unavailable-action feedback', async ({ page }) => {
  await page.goto('/');

  await dispatchShortcut(page, 'k', { ctrlKey: true });
  await page.getByPlaceholder('Type a command…').fill('stories panel');
  await page.getByRole('option', { name: /Show Stories Panel/ }).click({ force: true });
  await expect(page.getByRole('status')).toContainText(
    'Open a project before changing workspace panels.',
  );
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
