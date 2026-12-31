/** Exercise the real editor chrome with a synthetic project and a controlled desktop settings response. */
import { test, expect, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { installReviewBridge } from './review-bridge';

/* Use one initialization script so desktop settings are in effect before the shell mounts. */
async function openWorkspace(page: Page, scale = 100, theme = 'dark') {
  await installReviewBridge(page, 'single', {
    scale,
    theme,
    projectName: 'Long workspace name '.repeat(20),
  });
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await expect(page.locator('.cm-content').first()).toBeVisible();
}

test('restores wide preferences after narrow breakpoints and keeps focus controls reachable', async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openWorkspace(page);
  const context = page.getByRole('button', { name: 'Toggle context panel' });
  await expect(context).toHaveAttribute('aria-pressed', 'true');
  for (const width of [1180, 920, 800, 921, 1181, 1440]) {
    await page.setViewportSize({ width, height: 600 });
    await expect(context).toHaveAttribute('aria-pressed', width > 1180 ? 'true' : 'false');
  }
  await page.locator('.cm-content').first().focus();
  await page.keyboard.press('Control+Home');
  await page.keyboard.press('Shift+ArrowRight');
  await page.getByRole('button', { name: 'Enter focus mode' }).click();
  await expect(page.locator('.activity')).toBeHidden();
  await expect(page.locator('.cm-content').first()).toBeFocused();
  await page.setViewportSize({ width: 800, height: 600 });
  await page.getByRole('button', { name: 'Exit focus mode' }).press('Enter');
  await expect(page.locator('.cm-content').first()).toBeFocused();
  await expect(page.locator('.activity')).toBeVisible();
  expect(await page.evaluate(() => window.getSelection()?.toString())).toBe('T');
  await expect(page.getByText('Focus mode enabled', { exact: true })).toHaveCount(0);
  await page.setViewportSize({ width: 1440, height: 900 });
  await expect(context).toHaveAttribute('aria-pressed', 'true');
  await context.click();
  await page.setViewportSize({ width: 800, height: 600 });
  await page.setViewportSize({ width: 1440, height: 900 });
  await expect(context).toHaveAttribute('aria-pressed', 'false');
  await page.reload();
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await expect(context).toHaveAttribute('aria-pressed', 'false');
});

for (const scale of [85, 100, 130]) {
  test('compact titlebar and settings remain usable at ' + scale + ' percent', async ({ page }) => {
    await page.setViewportSize({ width: 800, height: 600 });
    await openWorkspace(page, scale);
    await page.locator('.cm-content').first().focus();
    await page.keyboard.type('Q');
    await expect(page.locator('.draft-state')).toBeVisible();
    await expect(page.getByTitle('Split editor')).toHaveCount(0);
    for (const width of [800, 920, 921, 1180, 1181, 1440, 800]) {
      await page.setViewportSize({ width, height: 600 });
      const outside = await page
        .locator('.titlebar .actions button,.titlebar .mbar-root')
        .evaluateAll((nodes) =>
          nodes
            .filter((node) => {
              const r = node.getBoundingClientRect();
              return (
                r.right > window.innerWidth + 0.5 ||
                r.left < 0 ||
                r.width < 1 ||
                r.bottom > window.innerHeight
              );
            })
            .map((node) => node.getAttribute('title') || node.textContent),
        );
      expect(outside).toEqual([]);
    }
    await page.getByRole('button', { name: 'Enter focus mode' }).click();
    await expect(page.getByRole('button', { name: 'Command palette', exact: true })).toBeInViewport(
      {
        ratio: 1,
      },
    );
    const exit = page.getByRole('button', { name: 'Exit focus mode' });
    await expect(exit.locator('span')).toBeInViewport({ ratio: 1 });
    await exit.click();
    const fonts = await page
      .locator('.mbar-root-label,.tab .label')
      .evaluateAll((nodes) =>
        nodes.map((node) => parseFloat(window.getComputedStyle(node).fontSize)),
      );
    expect(fonts.length).toBeGreaterThan(1);
    for (const size of fonts) expect(size).toBeCloseTo((12 * scale) / 100, 1);
    await page
      .getByRole('button', { name: /^Settings/ })
      .first()
      .click();
    await expect(page.locator('.settings-modal')).toBeVisible();
    const setting = await page
      .locator('.setting-label')
      .first()
      .evaluate((node) => parseFloat(window.getComputedStyle(node).fontSize));
    expect(setting).toBeCloseTo((12.5 * scale) / 100, 1);
    const select = page.locator('.set-select').first();
    expect(
      await select.evaluate((node) => parseFloat(window.getComputedStyle(node).fontSize)),
    ).toBeCloseTo((12 * scale) / 100, 1);
    await expect(select).toBeInViewport({ ratio: 1 });
  });
}

for (const theme of ['dark', 'light']) {
  test(
    'compact story tree uses independent actions and readable labels in ' + theme,
    async ({ page }) => {
      await page.setViewportSize({ width: 800, height: 600 });
      await openWorkspace(page, 100, theme);
      const story = page.locator('.story-head .tree-disclosure');
      await story.press('Space');
      await expect(story).toHaveAttribute('aria-expanded', 'false');
      await story.press('Enter');
      await expect(story).toHaveAttribute('aria-expanded', 'true');
      const category = page.locator('.world-category-head .tree-disclosure');
      await category.press('Enter');
      await expect(category).toHaveAttribute('aria-expanded', 'false');
      await category.press('Space');
      await expect(page.getByRole('button', { name: 'Open Dock' })).toBeVisible();
      await page.getByRole('button', { name: 'Opening', exact: true }).press('Enter');
      await expect(page.getByRole('button', { name: 'Close Opening' })).toBeVisible();
      expect(
        await page.locator('html').evaluate((node) => node.classList.contains('light-chrome')),
      ).toBe(theme === 'light');
      // Scan both the saved and unsaved state, whose labels use distinct inks.
      for (const dirty of [false, true]) {
        if (dirty) {
          await page.locator('.cm-content').first().focus();
          await page.keyboard.type('Q');
          await expect(page.locator('.draft-state')).toBeVisible();
        }
        const axe = await new AxeBuilder({ page })
          .withRules(['nested-interactive', 'color-contrast'])
          .analyze();
        expect(
          axe.violations.map((v) => [v.id, ...v.nodes.map((n) => [n.target, n.failureSummary])]),
        ).toEqual([]);
      }
    },
  );
}
