/** Exercise real editor input immediately after shortcuts without tabbing to fix focus. */
import { expect, test } from '@playwright/test';
import { installReviewBridge } from './review-bridge';

for (const [shortcut, label] of [
  ['Control+f', 'Find in chapter'],
  ['Control+Shift+f', 'Search project'],
]) {
  test(
    shortcut + ' captures typing, repeated commands and Escape without modifying prose',
    async ({ page }) => {
      await installReviewBridge(page);
      await page.goto('/');
      await page.getByRole('button', { name: /^Continue writing/ }).click();
      const editor = page.locator('.cm-content').first();
      const query = page.getByRole('textbox', { name: label, exact: true });
      await expect(editor).toHaveText('The bell rang quickly.');
      await editor.focus();
      await page.keyboard.press('Control+a');
      await page.keyboard.press(shortcut);
      await page.keyboard.type('compass');
      await expect(query).toHaveValue('compass');
      await page.keyboard.press(shortcut);
      await page.keyboard.type('bell');
      await expect(query).toHaveValue('bell');
      if (label === 'Find in chapter') {
        await page.keyboard.press('Enter');
      }
      await page.keyboard.press('Escape');
      await expect(editor).toBeFocused();
      // DOM selection belongs to the textbox until focus returns to CodeMirror.
      if (label === 'Find in chapter')
        await expect
          .poll(() => page.evaluate(() => window.getSelection()?.toString()))
          .toBe('bell');
      await expect(editor).toHaveText('The bell rang quickly.');
      if (label === 'Search project') {
        await page.getByRole('button', { name: 'Stories', exact: true }).click();
        await page.getByRole('button', { name: 'Search', exact: true }).click();
        await expect(query).toHaveValue('bell');
      }
    },
  );
}
