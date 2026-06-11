/**
 * Exercises the Clean prototype removal workflow through the desktop app. These tests protect
 * the user-visible shell behavior rather than isolated component details.
 */
import { expect, test } from '@playwright/test';

/**
 * Stores the sample Tokens value used by the Clean prototype removal workflow.
 */
const sampleTokens = [
  'Existing Project',
  'The Sun Shard Chronicles',
  'Hands That Listen',
  'chapter_03.md',
  'draft/book-1',
  'llama 3.1 8B',
  'Past · 3rd-close',
];

/**
 * Covers the behavior where the app home and workspace shell do not expose prototype project data.
 */
test('home and workspace shell do not expose prototype project data', async ({ page }) => {
  await page.goto('/');

  await expect(page.locator('.home-mark-name')).toHaveText('StoryWriter');
  await expect(page.getByRole('heading', { name: 'Recent projects' })).toBeVisible();

  for (const token of sampleTokens) {
    await expect(page.getByText(token)).toHaveCount(0);
  }
});
