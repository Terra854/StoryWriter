/** Drive the real selection toolbar and Ask composer without inference or project writes. */
import { expect, test, type Page } from '@playwright/test';
import { installReviewBridge } from './review-bridge';

/** Capture only synthetic local previews. Echo the approved range independently of the question. */
async function openDraft(page: Page) {
  await installReviewBridge(page);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  const editor = page.locator('.cm-content').first();
  await expect(editor).toContainText('The bell rang quickly.');
  await page.evaluate(() => {
    type Input = {
      question: string;
      selection_attachment?: { text: string; scope: string };
      loaded_document: { content: string };
    };
    const desktop = window as unknown as {
      askPreviews: Input[];
      __TAURI_INTERNALS__: {
        invoke: (command: string, args?: { request?: { input?: Input } }) => Promise<unknown>;
      };
    };
    const invoke = desktop.__TAURI_INTERNALS__.invoke;
    desktop.askPreviews = [];
    desktop.__TAURI_INTERNALS__.invoke = async (command, args) => {
      const result = await invoke(command, args);
      if (command !== 'prepare_ai_operation' || !args?.request?.input) return result;
      const input = args.request.input;
      desktop.askPreviews.push(input);
      const attachment = input.selection_attachment;
      if (!attachment) return result;
      return {
        ...(result as object),
        selection: {
          selected: attachment.text,
          excerpt:
            attachment.scope === 'selection' ? attachment.text : input.loaded_document.content,
          before_bytes: 0,
          after_bytes: 0,
          needs_choice: false,
        },
      };
    };
  });
  return editor;
}

/** Use keyboard positioning to select only the requested phrase in CodeMirror. */
async function attach(page: Page, start: number, length: number) {
  const editor = page.locator('.cm-content').first();
  await editor.focus();
  await page.keyboard.press('Control+Home');
  for (let i = 0; i < start; i++) await page.keyboard.press('ArrowRight');
  for (let i = 0; i < length; i++) await page.keyboard.press('Shift+ArrowRight');
  await page
    .getByRole('toolbar', { name: 'Selected text AI actions' })
    .getByRole('button', { name: 'Ask', exact: true })
    .click();
  await expect(page.getByLabel('Ask assistant')).toBeVisible();
}

test('an edited passage must be selected again before Ask can preview any prose', async ({
  page,
}) => {
  const editor = await openDraft(page);
  await attach(page, 4, 4);
  await editor.focus();
  await page.keyboard.press('Control+a');
  await page.keyboard.insertText('The violin played softly.');
  await expect(editor).toContainText('The violin played softly.');
  await expect(page.getByText('Passage changed', { exact: true })).toBeVisible();
  const question = page.getByLabel('Ask assistant');
  await question.fill('What can the reader hear?');
  const submit = question.locator('..').getByRole('button', { name: 'Ask', exact: true });
  await submit.click();
  await expect(
    page.getByText('Select the passage again or exit Ask mode before sending.'),
  ).toBeVisible();
  await expect(question).toHaveValue('What can the reader hear?');
  const previews = () =>
    page.evaluate(() => (window as unknown as { askPreviews: unknown[] }).askPreviews);
  expect(await previews()).toHaveLength(0);
  await attach(page, 4, 6);
  // The previous question survived. A new passage cannot inherit permission to use it.
  await expect(question).toHaveValue('What can the reader hear?');
  await expect(submit).toBeDisabled();
  expect(await previews()).toHaveLength(0);
  await page.getByRole('button', { name: 'Use my question', exact: true }).click();
  await submit.click();
  const dialog = page.getByRole('dialog', { name: 'Review AI request' });
  await expect(dialog.getByLabel('Passage context')).toHaveValue('selection');
  await expect(dialog).toContainText('violin');
  await expect(dialog).not.toContainText('played softly');
  expect(await previews()).toMatchObject([
    {
      question: 'What can the reader hear?',
      selection_attachment: {
        project_id: 'project',
        story_id: 'story',
        document_id: 'chapter',
        start: 4,
        end: 10,
        text: 'violin',
        scope: 'selection',
        generation: expect.any(Number),
      },
    },
  ]);
  await dialog.getByLabel('Passage context').selectOption('chapter');
  await expect(dialog).toContainText('The violin played softly.');
  await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
  await expect(question).toHaveValue('What can the reader hear?');
  const commands = await page.evaluate(
    () => (window as unknown as { reviewCommands: string[] }).reviewCommands,
  );
  expect(commands).not.toContain('ask_assistant_chat_with_progress');
  expect(commands).not.toContain('edit_manuscript_text');
});
