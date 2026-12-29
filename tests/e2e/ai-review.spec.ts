/** Drives the real workspace and review controls against an isolated in-memory desktop bridge. */
import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';

/** Keep service calls and project writes entirely in the browser for this smoke test. */
async function installReviewBridge(page: Page) {
  await page.addInitScript(() => {
    const project = {
      id: 'project',
      project_id: 'project',
      name: 'Review project',
      path: '/offline/project',
      root_path: '/offline/project',
    };
    const story = {
      id: 'story',
      project_id: 'project',
      name: 'Draft',
      kind: 'novel',
      status: 'draft',
      logline: '',
      timeline_anchor: null,
      display_order: 0,
    };
    const draft = {
      story_id: 'story',
      document_id: 'chapter',
      title: 'Opening',
      content: 'The bell rang quickly.',
      word_count: 4,
      scene_count: 1,
      last_saved_at: null,
      disk_version: 'initial',
    };
    const workspace = {
      project_id: 'project',
      project_name: project.name,
      root_path: project.path,
      active_story_id: 'story',
      active_document_id: 'chapter',
      stories: [story],
      documents: [{ ...draft, id: 'chapter', kind: 'chapter', display_order: 0, status: 'draft' }],
      world_entries: [],
      world_categories: [],
      open_tabs: [],
      tabs_initialized: false,
    };
    const profile = {
      id: 'local',
      name: 'Offline profile',
      model_name: 'Synthetic model',
      model_service_address: 'http://offline.test/v1',
      context_limit: 4096,
      request_mode: 'chat',
      compatibility_status: 'passed',
      temperature_defaults: { drafting: 0.4, editing: 0.3, analysis: 0.2 },
      capability_notes: [],
    };
    const hunk = {
      id: 'hunk',
      rangeStart: 9,
      rangeEnd: 21,
      originalText: 'rang quickly',
      replacementText: 'tolled once',
      status: 'pending',
    };
    let release: (() => void) | undefined;
    let calls = 0;
    let saves = 0;
    const requests: string[] = [];
    Object.assign(window, {
      reviewCommands: requests,
      __TAURI_EVENT_PLUGIN_INTERNALS__: { unregisterListener: () => {} },
      __TAURI_INTERNALS__: {
        metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main' } },
        transformCallback: () => 1,
        unregisterCallback: () => {},
        invoke: async (
          command: string,
          args: {
            request?: {
              operation_id: string;
              scope: { revision: number };
              content: string;
              revision_source?: string;
            };
            execution?: { profile_id: string };
            operationId?: string;
            action?: string;
            draft?: { content: string };
          } = {},
        ) => {
          requests.push(command);
          switch (command) {
            case 'plugin:event|listen':
              return 1;
            case 'get_settings':
              // Keep saves explicit so background timers cannot mask a keyboard action.
              return {
                settings: {
                  ai_endpoint_url: '',
                  active_theme: 'dark',
                  last_project_path: null,
                  values: { 'general.autosave': 'manual', 'privacy.localOnly': false },
                },
                warnings: [],
              };
            case 'list_recent_projects':
              return [project];
            case 'open_project':
              return project;
            case 'get_workspace_summary':
            case 'save_workspace_open_tabs':
              return workspace;
            case 'read_active_document':
            case 'read_project_document':
              return draft;
            case 'list_model_profiles':
              return { profiles: [profile], active_profile_id: 'local' };
            case 'manage_ai_capture':
              return { enabled: false, location: 'Temporary diagnostics', expires_at: null };
            case 'prepare_ai_operation':
              return {
                execution: {
                  version: 1,
                  operation_id: args.request?.operation_id,
                  preview_id: 'review',
                  scope_revision: args.request?.scope.revision,
                  profile_id: 'local',
                  route: 'direct',
                },
                expires_in_ms: 300000,
                destination: profile.model_service_address,
                model: profile.model_name,
                context_limit: 4096,
                settings: { temperature: 0.4 },
                included: [{ document_id: 'chapter', title: draft.title, reason: 'active target' }],
                omitted: [
                  { document_id: 'notes', title: 'Private notes', reason: 'outside scope' },
                ],
                budget: {
                  input_tokens: 300,
                  output_tokens: 256,
                  margin: 205,
                  shortfall: 0,
                  estimated: true,
                },
                routes: ['direct'],
                blockers: [],
              };
            case 'ask_assistant_chat_with_progress': {
              if (args.execution?.profile_id !== 'local') throw new Error('Missing approval');
              calls++;
              // The second response ends just before an existing period in the manuscript.
              const edit = calls === 2 ? { ...hunk, replacementText: 'tolled once.' } : hunk;
              // Stop resolves the first call with a deliberately late proposal.
              if (calls === 1)
                await new Promise<void>((resolve) => {
                  release = resolve;
                });
              return {
                assistant_message: {
                  id: 'answer-' + calls,
                  role: 'assistant',
                  text: 'Review the revised phrase.',
                  created_at: '2026-01-01',
                },
                parsed_response: {
                  workflow: 'assistant_chat',
                  status: 'success',
                  proposed_actions: [],
                  warnings: [],
                  errors: [],
                },
                prepared_request: { active_document: draft, context_plan: null },
                retrieval_steps: [],
                staged_edit: {
                  ...edit,
                  id: 'edit-' + calls,
                  title: 'Proposed change',
                  workflow: 'assistant_chat',
                  explanation: 'Review the revised phrase.',
                  hunks: [edit],
                },
                workspace,
              };
            }
            case 'cancel_ai_operation':
              release?.();
              return 'cancelled';
            case 'save_batch':
              return { records: [], damaged: 0 };
            case 'recover_editor_draft':
              if (args.action === 'write' && args.draft?.content === 'The bell tolled once.')
                requests.push('recovered-approved-edit');
              return null;
            case 'edit_manuscript_text':
              if (args.request?.revision_source === 'ai_assisted') requests.push('attributed-save');
              if (++saves === 1) throw new Error('Unable to save this draft. Try again.');
              return {
                active_document: { ...draft, content: args.request?.content, disk_version: 'next' },
              };
            default:
              return null;
          }
        },
      },
    });
  });
}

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
  expect((await commands()).filter((c) => c === 'ask_assistant_chat_with_progress')).toHaveLength(2);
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
