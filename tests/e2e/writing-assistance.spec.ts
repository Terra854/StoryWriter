/** Exercises cursor review in the real editor with an offline, non-writing bridge. */
import { expect, test } from '@playwright/test';
import { installReviewBridge } from './review-bridge';

for (const location of ['blank', 'middle', 'end']) {
  test('review continuation at ' + location, async ({ page }) => {
    await installReviewBridge(page, location === 'blank' ? 'blank' : 'single');
    await page.goto('/');
    await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
    const editor = page.locator('.cm-content').first();
    await editor.focus();
    await page.keyboard.press(location === 'middle' ? 'Control+Home' : 'Control+End');
    if (location === 'middle') for (let i = 0; i < 4; i++) await page.keyboard.press('ArrowRight');
    await page.keyboard.press('Control+Enter');
    const brief = page.getByRole('dialog', { name: 'Continue from cursor' });
    await brief.getByLabel('Maximum words').fill('501');
    const review = brief.getByRole('button', { name: 'Review request' });
    await expect(review).toBeDisabled();
    await brief.getByLabel('Maximum words').fill('32');
    await brief.getByLabel('Writing brief').fill('Keep the bell in view.');
    await review.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Review AI request' });
    await expect(dialog).toContainText('32 words');
    const original = location === 'blank' ? '' : 'The bell rang quickly.';
    await expect(editor).toHaveText(original);
    await dialog.getByRole('button', { name: 'Approve and send' }).press('Enter');
    await expect(editor.locator('.cm-ai-diff-widget')).toBeVisible();
    await page
      .locator('.ai-staged-edit-bar')
      .getByRole('button', { name: 'Reject', exact: true })
      .press('Enter');
    await expect(editor).toHaveText(original);
    await editor.focus();
    await page.keyboard.press(location === 'middle' ? 'Control+Home' : 'Control+End');
    if (location === 'middle') for (let i = 0; i < 4; i++) await page.keyboard.press('ArrowRight');
    await page.keyboard.press('Control+Enter');
    await review.press('Enter');
    await dialog.getByRole('button', { name: 'Approve and send' }).press('Enter');
    await page.getByRole('button', { name: 'Accept all' }).press('Enter');
    await expect(editor).toHaveText(
      location === 'blank'
        ? 'Silence.'
        : location === 'end'
          ? original + ' Then silence.'
          : 'The brass bell rang quickly.',
    );
    await editor.focus();
    await page.keyboard.press('Control+z');
    await expect(editor).toHaveText(original);
    expect(
      await page.evaluate(() => (window as Window & { reviewCommands?: string[] }).reviewCommands),
    ).not.toContain('edit_manuscript_text');
  });
}

test('custom dialogue directions reach approval and cancel without sending', async ({ page }) => {
  await installReviewBridge(page);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  const editor = page.locator('.cm-content').first();
  await editor.focus();
  await page.keyboard.press('Control+a');
  await page
    .getByRole('toolbar', { name: 'Selected text AI actions' })
    .getByRole('button', { name: /Custom/ })
    .press('Enter');
  const brief = page.getByRole('dialog', { name: 'Revise selection' });
  await brief.getByLabel('Revision approach').selectOption('dialogue');
  await brief.getByLabel('Writing brief').fill('Keep the bell.');
  await brief.getByLabel(/Scene intent/).fill('Build suspense.');
  await brief.getByRole('button', { name: 'Review request' }).press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Review AI request' });
  await expect(dialog).toContainText('Tighten the dialogue');
  await expect(dialog).toContainText('Keep the bell.');
  await expect(dialog).toContainText('Build suspense.');
  await dialog.getByRole('button', { name: 'Cancel preview' }).press('Enter');
  await expect(editor).toHaveText('The bell rang quickly.');
});
test('keyboard opens local craft review without model approval', async ({ page }) => {
  await installReviewBridge(page);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await page.getByRole('button', { name: 'Open Assistant', exact: true }).press('Enter');
  await page.getByRole('button', { name: 'Review story craft', exact: true }).press('Enter');
  await page.getByRole('button', { name: 'Start review', exact: true }).press('Enter');
  await expect(page.getByLabel('Chapter coverage')).toHaveAttribute('value', '1');
  expect(
    await page.evaluate(() => (window as Window & { reviewCommands?: string[] }).reviewCommands),
  ).not.toContain('prepare_ai_operation');
});

test('correcting a repeated closing sentence restages only the insertion', async ({ page }) => {
  await installReviewBridge(page, 'echo');
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  const editor = page.locator('.cm-content').first();
  await editor.focus();
  await page.keyboard.press('Control+Home');
  for (let i = 0; i < 21; i++) await page.keyboard.press('ArrowRight');
  await page.keyboard.press('Control+Enter');
  await page.getByRole('button', { name: 'Review request', exact: true }).press('Enter');
  await page.getByRole('button', { name: 'Approve and send' }).press('Enter');
  const preview = page.getByRole('region', { name: 'Joined text preview' });
  await expect(preview).toContainText('repeats the next sentence');
  await preview.getByRole('button', { name: 'Preview correction' }).press('Enter');
  await expect(preview.locator('mark')).toHaveText('A thick fog clung to the water.');
  await page.getByRole('button', { name: 'Accept all', exact: true }).press('Enter');
  await expect(editor).toHaveText(
    'The ferry bell rang. A thick fog clung to the water. Mara took the oars.',
  );
  await editor.focus();
  await page.keyboard.press('Control+z');
  await expect(editor).toHaveText('The ferry bell rang. Mara took the oars.');
});

test('moving the caret invalidates a pending insertion', async ({ page }) => {
  await installReviewBridge(page);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  const editor = page.locator('.cm-content').first();
  await editor.focus();
  await page.keyboard.press('Control+End');
  await page.keyboard.press('Control+Enter');
  await page.getByRole('button', { name: 'Review request', exact: true }).press('Enter');
  await page.getByRole('button', { name: 'Approve and send' }).press('Enter');
  await expect(editor.locator('.cm-ai-diff-widget')).toBeVisible();
  await editor.focus();
  await page.keyboard.press('Control+Home');
  await page.getByRole('button', { name: 'Accept all', exact: true }).press('Enter');
  await expect(editor).toHaveText('The bell rang quickly.');
  await expect(page.getByText(/cursor or draft changed/).first()).toBeVisible();
});

test('drafting steps stay private and rejection never advances the sequence', async ({ page }) => {
  await installReviewBridge(page, 'single');
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  const editor = page.locator('.cm-content').first();
  await editor.focus();
  await page.keyboard.press('Control+End');
  await page.getByRole('button', { name: 'Open Assistant', exact: true }).press('Enter');
  const open = page.getByRole('button', { name: 'Draft in steps' });
  await open.press('Enter');
  const steps = page.getByRole('dialog', { name: 'Draft in steps' });
  for (const direction of ['Keep the bell in sight.', 'Private future plot twist.']) {
    await steps.getByLabel('Step directions').fill(direction);
    await steps.getByRole('button', { name: 'Add step' }).press('Enter');
  }
  await steps.getByRole('button', { name: 'Review step 1 at cursor' }).press('Enter');
  const brief = page.getByRole('dialog', { name: 'Continue from cursor' });
  await expect(brief.getByLabel('Writing brief')).toHaveValue('Keep the bell in sight.');
  await brief.getByRole('button', { name: 'Review request' }).press('Enter');
  const preview = page.getByRole('dialog', { name: 'Review AI request' });
  await expect(preview).toContainText('Keep the bell in sight.');
  await expect(preview).not.toContainText('Private future plot twist.');
  await preview.getByRole('button', { name: 'Approve and send' }).press('Enter');
  await expect(editor.locator('.cm-ai-diff-widget')).toBeVisible();
  await page.locator('.ai-staged-edit-bar')
    .getByRole('button', { name: 'Reject', exact: true }).press('Enter');
  await expect(editor).toHaveText('The bell rang quickly.');
  await open.press('Enter');
  await expect(steps).toContainText('0 of 2 marked done');
  await steps.getByRole('button', { name: 'Mark step 1 done' }).press('Enter');
  await expect(steps).toContainText('1 of 2 marked done');
  await expect(editor).toHaveText('The bell rang quickly.');
});
