/** Drives the real workspace and review controls against an isolated in-memory desktop bridge. */
import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';

import { installReviewBridge } from './review-bridge';

/** Use native keyboard activation, including disabled states and focus restoration. */
async function activate(page: Page, name: string) {
  const button = page.getByRole('button', { name, exact: true });
  await expect(button).toBeEnabled();
  await button.focus();
  await page.keyboard.press('Enter');
}

/** Each request needs a fresh visible destination and approval. */
async function submit(page: Page) {
  await page.getByLabel('Ask assistant').fill('Edit the bell phrase.');
  await activate(page, 'Ask');
  const dialog = page.getByRole('dialog', { name: 'Review AI request' });
  await expect(dialog).toContainText('http://offline.test/v1');
  await expect(dialog).toContainText('Private notes');
  await expect(dialog).toContainText('outside scope');
  await activate(page, 'Approve and send');
  await expect(dialog).not.toBeVisible();
}

/** The offline bridge never invokes a real model or writes an author document. */
async function stagedReview(page: Page, scenario: 'partial' | 'repeat') {
  await installReviewBridge(page, scenario);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await activate(page, 'Open Assistant');
  await submit(page);
  await expect(page.getByRole('region', { name: 'Joined text preview' })).toBeVisible();
  return page.locator('.cm-content').first();
}

test('accepting the first change leaves the shifted second change pending and undoable', async ({
  page,
}) => {
  const editor = await stagedReview(page, 'partial');
  await expect(page.getByRole('button', { name: 'Reject all' })).toBeVisible();
  await activate(page, 'Accept change 1');
  await expect(editor.locator('.cm-ai-diff-delete')).toHaveText('rang quickly');
  await expect(editor).toContainText('The chime rang quickly');
  await editor.getByRole('button', { name: 'Reject', exact: true }).click();
  await expect(editor.locator('.cm-ai-diff-widget')).toHaveCount(0);
  await expect(editor).toHaveText('The chime rang quickly.');
  await page.keyboard.press('Control+z');
  await expect(editor).toHaveText('The bell rang quickly.');
});

test('rejecting one change neither edits the draft nor rejects its independent neighbor', async ({
  page,
}) => {
  const editor = await stagedReview(page, 'partial');
  await editor.getByRole('button', { name: 'Reject change 1' }).click();
  await expect(editor.locator('.cm-ai-diff-delete')).toHaveText('rang quickly');
  await activate(page, 'Accept');
  await expect(editor).toHaveText('The bell tolled once.');
  await page.keyboard.press('Control+s');
  await expect
    .poll(() =>
      page.evaluate(() => (window as typeof window & { reviewCommands: string[] }).reviewCommands),
    )
    .toContain('attributed-save');
});

/** The second chapter deliberately has identical prose. Only the first owns the
 * proposal, including decisions and corrections made after the original reply. */
/** Add another openable chapter to exercise independent requests on identical drafts. */
async function twoChapters(page: Page, scenario: 'single' | 'partial') {
  await installReviewBridge(page, scenario);
  await page.goto('/');
  await page.evaluate(async () => {
    const bridge = (
      window as unknown as {
        __TAURI_INTERNALS__: {
          invoke: (name: string, args?: { documentId?: string }) => Promise<unknown>;
        };
      }
    ).__TAURI_INTERNALS__;
    const invoke = bridge.invoke;
    const original = (await invoke('read_active_document')) as object;
    const second = {
      ...original,
      id: 'second',
      document_id: 'second',
      title: 'Second',
      kind: 'chapter',
      display_order: 1,
      status: 'draft',
      disk_version: 'second',
    };
    bridge.invoke = async (name, args) => {
      if (name === 'get_workspace_summary' || name === 'save_workspace_open_tabs') {
        const workspace = (await invoke(name, args)) as { documents: object[] };
        return { ...workspace, documents: [...workspace.documents, second] };
      }
      if (name === 'read_project_document' || name === 'focus_project_document')
        return args?.documentId === 'second' ? second : original;
      return invoke(name, args);
    };
  });
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await activate(page, 'Open Assistant');
}

test('a background request leaves the next chapter’s Ask and Stop buttons clickable', async ({ page }) => {
  await twoChapters(page, 'single');
  await submit(page);
  const second = page.getByRole('button', { name: 'Open Second', exact: true }).first();
  if (!(await second.isVisible())) await activate(page, 'Stories');
  await second.press('Enter');
  const input = page.getByLabel('Ask assistant');
  if (!(await input.isVisible())) await activate(page, 'Open Assistant');
  const background = page.getByRole('region', { name: 'Background AI requests' });
  await expect(background).toContainText('Opening');
  await input.fill('Private second prompt');
  // Use real pointer checks here. A floating queue used to cover these controls at 800×600.
  await page.getByRole('button', { name: 'Ask', exact: true }).click();
  await activate(page, 'Approve and send');
  await expect(page.getByText(/Waiting for model server/).first()).toBeVisible();
  await page.getByRole('button', { name: 'Stop', exact: true }).click();
  await expect(background).toContainText('Opening');
  await background.getByRole('button', { name: 'Stop Opening' }).click();
  await expect(background).toHaveCount(0);
  const commands = await page.evaluate(() => (window as typeof window & { reviewCommands: string[] }).reviewCommands);
  expect(commands.filter((command) => command === 'ask_assistant_chat_with_progress')).toHaveLength(1);
});

test('returning to a partial review preserves the correction and never revives rejected text', async ({
  page,
}) => {
  await twoChapters(page, 'partial');
  await submit(page);
  const editor = page.locator('.cm-content').first();
  const changes = editor.locator('.cm-ai-diff-delete');
  await editor.getByRole('button', { name: 'Reject change 1' }).press('Enter');
  await expect(changes).toHaveText('rang quickly');
  await activate(page, 'Edit replacement');
  await page.getByLabel('Replacement text').fill('rang twice');
  await activate(page, 'Preview changes');
  await expect(editor.locator('.cm-ai-diff-insert')).toHaveText('rang twice');
  const open = (title: string) =>
    page.getByRole('button', { name: 'Open ' + title, exact: true }).first();
  if (!(await open('Second').isVisible())) await activate(page, 'Stories');
  await open('Second').press('Enter');
  await expect(changes).toHaveCount(0);
  await open('Opening').press('Enter');
  await expect(changes).toHaveText('rang quickly');
  const reopen = page.getByRole('button', { name: 'Review changes', exact: true });
  if (!(await reopen.isVisible())) await activate(page, 'Open Assistant');
  await reopen.press('Enter');
  await expect(editor.locator('.cm-ai-diff-insert')).toHaveText('rang twice');
  await activate(page, 'Accept');
  await expect(editor).toHaveText('The bell rang twice.');
  await expect(page.getByText('Review complete', { exact: true })).toBeVisible();
  await expect(reopen).toHaveCount(0);
});

test('repeated neighboring action requires an explicit decision and can be kept', async ({
  page,
}) => {
  const editor = await stagedReview(page, 'repeat');
  const joined = page.getByRole('region', { name: 'Joined text preview' });
  await expect(joined.getByRole('alert')).toContainText('mara shook her head');
  await activate(page, 'Accept');
  await expect(joined).toBeVisible();
  await activate(page, 'Accept all as shown');
  await expect(editor.locator('.cm-line')).toHaveText([
    'The bell tolled once. Mara shook her head.',
    'Mara shook her head.',
  ]);
});

test('keyboard preview, Stop, review, reject and recover an unsaved edit', async ({ page }) => {
  await installReviewBridge(page);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await activate(page, 'Open Assistant');
  const editor = page.locator('.cm-content').first();
  const commands = () =>
    page.evaluate(() => (window as typeof window & { reviewCommands: string[] }).reviewCommands);
  await submit(page);
  await expect.poll(commands).toContain('ask_assistant_chat_with_progress');
  await activate(page, 'Stop');
  await expect.poll(commands).toContain('cancel_ai_operation');
  await expect(page.getByRole('button', { name: 'Accept', exact: true })).toHaveCount(0);
  await expect(editor).toContainText('The bell rang quickly.');
  await submit(page);
  const joined = page.getByRole('region', { name: 'Joined text preview' });
  await expect(joined).toContainText('The bell tolled once..');
  await activate(page, 'Preview correction');
  await expect(joined).toContainText('The bell tolled once.');
  await expect(joined).not.toContainText('once..');
  expect((await commands()).filter((c) => c === 'ask_assistant_chat_with_progress')).toHaveLength(
    2,
  );
  await page.locator('.ai-staged-edit-bar').getByRole('button', { name: 'Reject' }).press('Enter');
  await expect(editor).toContainText('The bell rang quickly.');
  await expect(editor).toBeFocused();
  expect(await commands()).not.toContain('edit_manuscript_text');
  await submit(page);
  await activate(page, 'Accept');
  await expect(editor).toContainText('The bell tolled once.');
  await page.keyboard.press('Control+s');
  await expect.poll(commands).toContain('attributed-save');
  await expect.poll(commands).toContain('recovered-approved-edit');
  await expect(page.getByText(/Unable to save this draft/).first()).toBeVisible();
  await expect(editor).toContainText('The bell tolled once.');
  await page.keyboard.press('Control+s');
  await expect
    .poll(async () => (await commands()).filter((c) => c === 'edit_manuscript_text').length)
    .toBe(2);
  await expect(editor).toContainText('The bell tolled once.');
});

/** A session owns private text even when the compact layout has to unmount the composer. */
test('unsent questions survive panels and tabs but stay out of another chapter and project session', async ({ page }) => {
  await twoChapters(page, 'partial');
  const field = page.getByLabel('Ask assistant');
  const openAssistant = async () => {
    if (!(await field.isVisible())) await activate(page, 'Open Assistant');
    await expect(field).toBeVisible();
  };
  const original = 'Check the bell without sending this draft.';
  await field.fill(original);
  await activate(page, 'Toggle context panel');
  await expect(field).toBeHidden();
  await openAssistant();
  await expect(field).toHaveValue(original);

  const second = page.getByRole('button', { name: 'Open Second', exact: true }).first();
  if (!(await second.isVisible())) await activate(page, 'Stories');
  await second.press('Enter');
  await openAssistant();
  await expect(field).toHaveValue('');
  await activate(page, 'Opening');
  await expect(field).toHaveValue(original);

  const closeProject = async () => {
    await page.locator('.mbar').getByText('File', { exact: true }).click();
    await page.getByText('Close project', { exact: true }).click();
    await expect(page.getByRole('dialog')).not.toContainText(original);
  };
  await closeProject();
  await activate(page, 'Keep editing');
  await expect(field).toHaveValue(original);
  await closeProject();
  await activate(page, 'Discard drafts');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await openAssistant();
  await expect(field).toHaveValue('');
  const commands = await page.evaluate(() => (window as typeof window & { reviewCommands: string[] }).reviewCommands);
  expect(commands).not.toContain('ask_assistant_chat_with_progress');
});

/** Check the same selected destination through Settings, chat and the separate audit action. */
test('a tested neighbor cannot silently replace the chosen continuity profile', async ({ page }) => {
  await installReviewBridge(page, 'mixed');
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await activate(page, 'Continuity');
  const run = page.getByRole('button', { name: 'Run audit', exact: true });
  const panel = page.locator('.continuity-audit-panel');
  await expect(panel).toContainText('Draft model');
  await expect(run).toBeDisabled();
  await activate(page, 'Check model profile');
  await expect(page.getByRole('button', { name: 'Test Draft model', exact: true })).toBeFocused();
  await page.keyboard.press('Escape');
  await activate(page, 'Open Assistant');
  await expect(page.getByRole('button', { name: 'Assistant model profile' })).toContainText('Draft model');
  await activate(page, 'Assistant model profile');
  await page.getByRole('option', { name: /Offline profile/ }).click();
  if (!(await run.isVisible())) await activate(page, 'Continuity');
  await expect(panel).toContainText('Offline profile');
  await expect(run).toBeEnabled();
  const commands = await page.evaluate(() => (window as typeof window & { reviewCommands: string[] }).reviewCommands);
  expect(commands).not.toContain('detect_model_capabilities');
  expect(commands).not.toContain('prepare_ai_operation');
});
