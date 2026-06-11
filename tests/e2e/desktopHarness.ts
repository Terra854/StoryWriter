/**
 * Provides the Playwright helpers that start and drive the desktop app during end-to-end smoke
 * tests.
 */
import type { Page } from '@playwright/test';

/**
 * Navigates Playwright to the app root so individual smoke specs can start from the same shell
 * state.
 */
export async function openHome(page: Page) {
  await page.goto('/');
}
