/**
 * Exercises the Start from home workflow through the desktop app. These tests protect the
 * user-visible shell behavior rather than isolated component details.
 */
import { expect, test } from '@playwright/test';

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
