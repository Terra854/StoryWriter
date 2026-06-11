/**
 * Exercises the Create a project workflow through the desktop app. These tests protect the
 * user-visible shell behavior rather than isolated component details.
 */
import { expect, test } from '@playwright/test';

/**
 * Covers the behavior where the app new project action opens the project creation workflow.
 */
test('new project action opens the project creation workflow', async ({ page }) => {
  await page.goto('/');

  await page.getByRole('button', { name: 'New project' }).click();
  await expect(page.getByRole('heading', { name: 'New project' })).toBeVisible();
  await expect(page.getByLabel('Project name')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Create project' })).toBeDisabled();
  await page.getByLabel('Project name').fill('E2E Project');
  await expect(page.getByRole('button', { name: 'Create project' })).toBeEnabled();
});
