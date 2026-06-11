/**
 * Exercises the Platform neutral title bar workflow through the desktop app. These tests
 * protect the user-visible shell behavior rather than isolated component details.
 */
import { expect, test } from '@playwright/test';

/**
 * Covers the behavior where the app title bar uses neutral spacing instead of macOS traffic lights.
 */
test('title bar uses neutral spacing instead of macOS traffic lights', async ({ page }) => {
  await page.goto('/');

  await expect(page.locator('.traffic-spacer')).toHaveCount(1);
  await expect(page.locator('.traffic .dot')).toHaveCount(0);
});
