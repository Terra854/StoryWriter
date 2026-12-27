/** Keyboard journey through real workspace panels with a synthetic, offline Tauri command bridge. */
import { expect, test, type Page } from '@playwright/test';

/** Only mock the desktop boundary. Use the actual tab manager, editor and asynchronous components. */
async function memoryWorkspace(page: Page) {
  await page.addInitScript(() => {
    const project = {
      id: 'project',
      project_id: 'project',
      name: 'Memory rehearsal',
      path: '/offline/atlas',
    };
    const stories = ['First', 'Second'].map((name, index) => ({
      id: name,
      name,
      project_id: project.id,
      display_order: index,
      kind: 'novel',
      status: 'draft',
      logline: '',
      timeline_anchor: null,
    }));
    const drafts = stories.map((story) => ({
      id: 'opening',
      document_id: 'opening',
      story_id: story.id,
      title: 'Opening',
      content:
        story.id === 'First' ? 'The winter ferry.' : '😀 İ e\u0301 The quartz compass was lost.',
      kind: 'chapter',
      status: 'draft',
      display_order: 0,
      word_count: 6,
      scene_count: 1,
      last_saved_at: null,
      disk_version: 'draft',
    }));
    const category = {
      id: 'places',
      name: 'Place',
      plural_name: 'Places',
      display_order: 0,
      icon_key: 'map',
      accent_color: 'gold',
    };
    const entry = {
      id: 'harbor',
      project_id: project.id,
      category_id: 'places',
      name: 'Harbor',
      status: 'canon',
      aliases: [],
      pinned: false,
      summary: 'Ferry dock',
    };
    const workspace = {
      project_id: project.id,
      root_path: project.path,
      project_name: project.name,
      stories,
      documents: drafts,
      active_story_id: 'First',
      active_document_id: 'opening',
      world_entries: [entry],
      world_categories: [category],
      open_tabs: [],
      tabs_initialized: false,
    };
    const anchor = (fact: boolean) => {
      const quote = fact ? 'quartz' : 'quartz compass';
      const text = fact ? 'Cargo: quartz' : drafts[1].content;
      const start = text.indexOf(quote);
      return {
        source: {
          project_id: project.id,
          kind: fact ? 'world_fact' : 'manuscript',
          story_id: fact ? null : 'Second',
          document_id: fact ? 'harbor' : 'opening',
        },
        title: fact ? 'Harbor' : 'Opening',
        story_name: fact ? null : 'Second',
        field: fact ? 'cargo' : 'body',
        version: 'one',
        start,
        end: start + quote.length,
        quote,
        before: text.slice(0, start),
        after: text.slice(start + quote.length),
      };
    };
    let status = 'proposed';
    const details = () => ({
      workspace,
      entry,
      notes: 'Ferry dock',
      disk_version: status,
      facts: [
        {
          id: 'cargo',
          predicate: 'Cargo',
          value: 'quartz',
          source: 'Second opening',
          status,
          provenance: anchor(false),
        },
      ],
      assessments: [{ classification: status }],
    });
    Object.assign(window, {
      __TAURI_EVENT_PLUGIN_INTERNALS__: { unregisterListener: () => {} },
      __TAURI_INTERNALS__: {
        metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main' } },
        transformCallback: () => 1,
        unregisterCallback: () => {},
        invoke: async (
          command: string,
          args: {
            storyId?: string;
            request?: {
              action: string;
              expected_disk_version: string;
              fact_id: string;
              entry_id: string;
              anchors: unknown[];
              query: string;
            };
          } = {},
        ) => {
          const request = args.request;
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
                  values: { 'general.autosave': 'manual', 'privacy.localOnly': true },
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
              return drafts[0];
            case 'read_project_document':
              return drafts.find((d) => d.story_id === args.storyId);
            case 'list_model_profiles':
              return { profiles: [], active_profile_id: null };
            case 'search_filters':
              return { stories: [], categories: [], statuses: [] };
            case 'read_world_entry':
              return details();
            case 'search_story_memory': {
              const results =
                request?.query === 'quartz'
                  ? [false, true].map((fact) => ({
                      anchor: anchor(fact),
                      reason: fact ? 'Proposed fact' : 'Manuscript body',
                      score: 1,
                      snippet: fact ? 'Cargo quartz' : drafts[1].content,
                    }))
                  : [];
              return {
                results,
                total: results.length,
                page: 1,
                coverage: { searched: 3, failed: [] },
              };
            }
            case 'validate_story_evidence':
              return {
                dependencies_current: true,
                results: request?.anchors.map((a) => ({ status: 'current', anchor: a })),
              };
            case 'review_world_fact':
              if (
                request?.action !== 'accept' ||
                request.expected_disk_version !== 'proposed' ||
                request.entry_id !== 'harbor' ||
                request.fact_id !== 'cargo'
              )
                throw Error('Invalid decision');
              status = 'accepted';
              return details();
            default:
              return null;
          }
        },
      },
    });
  });
}

/** Reach a visible control through actual sequential focus, including the compact panel layout. */
async function tabTo(page: Page, target: import('@playwright/test').Locator) {
  await expect(target).toBeVisible();
  for (let i = 0; i < 90; i++) {
    if (await target.evaluate((el) => el === document.activeElement)) return;
    await page.keyboard.press('Tab');
  }
  throw new Error('Target could not be reached by keyboard');
}

test('follow a passage across stories, inspect and accept its proposed fact with the keyboard', async ({
  page,
}) => {
  await memoryWorkspace(page);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  const editor = page.locator('.cm-content').first();
  await expect(editor).toContainText('winter ferry');
  const search = page.getByLabel('Search project', { exact: true });
  await page.keyboard.press('Control+Shift+f');
  await tabTo(page, search);
  await page.keyboard.type('quartz');
  await expect(page.getByText(/2 of 2 matches/)).toBeVisible();
  await tabTo(page, page.getByRole('button', { name: /Manuscript Opening Second/ }));
  await page.keyboard.press('Enter');
  await expect(editor).toBeFocused();
  await expect(editor).toContainText('quartz compass');
  await expect
    .poll(() => page.evaluate(() => window.getSelection()?.toString()))
    .toBe('quartz compass');
  await page.keyboard.press('Control+Shift+f');
  await tabTo(page, search);
  if ((await search.inputValue()) !== 'quartz') await page.keyboard.type('quartz');
  await tabTo(page, page.getByRole('button', { name: /Fact Harbor/ }));
  await page.keyboard.press('Enter');
  const fact = page.getByRole('article', { name: 'Cargo fact' });
  await expect(fact).toBeFocused();
  await expect(fact).toContainText('Second opening');
  await expect(fact).toContainText('proposed');
  await tabTo(page, page.getByRole('button', { name: 'Accept Cargo' }));
  await page.keyboard.press('Enter');
  await expect(fact).toContainText('accepted');
  await tabTo(page, fact.getByRole('button', { name: /Open source/ }));
  await page.keyboard.press('Enter');
  await expect(editor).toBeFocused();
  await expect
    .poll(() => page.evaluate(() => window.getSelection()?.toString()))
    .toBe('quartz compass');
  await expect(editor).toContainText('The quartz compass was lost.');
});
