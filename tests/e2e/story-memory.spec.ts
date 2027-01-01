/** Keyboard journey through real workspace panels with a synthetic, offline Tauri command bridge. */
import { expect, test, type Page } from '@playwright/test';
import { measureEditorScheduling } from './editor-scheduling';

/** Hold one simulated acknowledgement without sleeping or copying manuscript text to the runner. */
type CheckpointProbe = {
  expectedKeys: number;
  started: number | null;
  release?: () => void;
  firstIntact: boolean;
  overtaken: boolean;
  latestIntact: boolean;
};

/** Only mock the desktop boundary. Use the actual tab manager, editor and asynchronous components. */
async function memoryWorkspace(
  page: Page,
  sample?: {
    blocks: number;
    mark: string;
    entries: number;
    crlf?: boolean;
    dense?: boolean;
    variant?: 'verified' | 'multiline' | 'choices' | 'single-line' | 'editorial' | 'checkpoint';
    session?: boolean;
  },
) {
  await page.addInitScript((sample) => {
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
        story.id === 'First'
          ? sample
            ? 'The winter ferry. ' +
              sample.mark +
              ('A small brown dog ran past the open door today.\n\n'.repeat(10) + '---\n\n')
                .repeat(sample.blocks)
                .replaceAll(
                  '\n',
                  sample.variant === 'single-line' ? ' ' : sample.crlf ? '\r\n' : '\n',
                )
            : 'The winter ferry.\r\n\r\n---\r\n\r\nThe crossing.'
          : '😀 İ e\u0301 The quartz compass was lost.',
      kind: 'chapter',
      status: 'draft',
      display_order: 0,
      word_count: 6,
      scene_count: 1,
      last_saved_at: null,
      disk_version: 'draft',
    }));
    // Supply an exact saved occurrence, including its original raw neighborhood. The
    // repeated body stays identical to the unlinked control in both density cases.
    if (sample?.variant === 'verified') {
      const raw = drafts[0].content;
      const quote = 'winter ferry';
      const start = raw.indexOf(quote);
      const end = start + quote.length;
      Object.assign(drafts[0], {
        entity_links: [
          {
            id: 'binding',
            entry_id: 'entry1',
            document_id: 'opening',
            range_start: start,
            range_end: end,
            text: quote,
            status: 'verified',
            anchor: {
              source: {
                project_id: project.id,
                story_id: 'First',
                document_id: 'opening',
                kind: 'manuscript',
              },
              version: 'draft',
              field: 'body',
              start,
              end,
              quote,
              before: raw.slice(0, start),
              after: raw.slice(end, end + 24),
              title: 'Opening',
              story_name: 'First',
            },
          },
        ],
      });
    }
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
    // Hold all secondary reads until a real keystroke reaches CodeMirror. This makes a
    // regression in first-paint ordering deterministic, regardless of host CPU load.
    let release!: () => void;
    const blocked = new Promise<void>((resolve) => {
      release = resolve;
    });
    if (sample?.session) {
      for (let i = 1; i < 80; i++)
        drafts.push({ ...drafts[0], id: 'c' + i, document_id: 'c' + i, title: 'Chapter ' + i });
      window.addEventListener('sw-resume-reads', () => release(), { once: true });
    }
    const workspace = {
      project_id: project.id,
      root_path: project.path,
      resolved_root: 'original-project-root',
      project_name: project.name,
      stories,
      documents: drafts,
      active_story_id: 'First',
      active_document_id: 'opening',
      world_entries: sample
        ? Array.from({ length: sample.entries }, (_, i) => ({
            ...entry,
            id: 'entry' + i,
            name: 'FictionalPlace' + i,
            aliases:
              sample.variant === 'choices' && i < 2
                ? ['brown dog']
                : sample.variant === 'multiline' && i === 1
                  ? ['Unused\nAlias']
                  : sample.dense && i === 0
                    ? ['brown dog']
                    : [],
          }))
        : [entry],
      world_categories: [category],
      open_tabs: sample?.session
        ? drafts
            .filter((d) => d.story_id === 'First')
            .map((d) => ({
              id: 'First:' + d.id,
              story_id: 'First',
              document_id: d.id,
              kind: 'manuscript',
            }))
        : [],
      active_tab_id: sample?.session ? 'First:opening' : null,
      tabs_initialized: !!sample?.session,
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
            action?: string;
            draft?: { content: string };
            guard?: { expected_project_id: string; expected_root: string };
            storyId?: string;
            documentId?: string;
            request?: {
              action: string;
              expected_disk_version: string;
              fact_id: string;
              entry_id: string;
              anchors: unknown[];
              query: string;
              semantic?: boolean;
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
            case 'project_backup_schedule':
              return { schedule: null, error: null };
            case 'get_workspace_summary':
            case 'save_workspace_open_tabs':
              return workspace;
            case 'load_publication_profile':
              return {
                version: 'test',
                profile: {
                  title: 'Ferry',
                  byline: '',
                  language: 'en',
                  rights: '',
                  dedication: '',
                  front: '',
                  back: '',
                  presets: [],
                  layout: {
                    numbering: 'arabic',
                    start: 1,
                    show_titles: true,
                    indent: true,
                    spacing: 0,
                    separator: '***',
                    chapter_break: true,
                    page_size: 'book',
                    font_size: 12,
                    header: false,
                  },
                },
              };
            case 'review_scene_change': {
              // Native transform/recovery is covered in Rust. Enforce the exact renderer
              // handshake here and expose the acknowledged new body to a subsequent read.
              const call = args as unknown as {
                request: {
                  action: {
                    kind: string;
                    index: number;
                    to: number;
                    plan?: { title: string; year: number };
                  };
                  guards: { version: string }[];
                };
                token: string | null;
              };
              const action = call.request.action;
              if (action.kind === 'plan' && action.index === 1 && !call.token) {
                return {
                  token: 'preview-only',
                  changes: [
                    {
                      id: 'opening',
                      title: 'Opening',
                      before: drafts[0].content,
                      after: drafts[0].content,
                      records: [{ id: 'planned', index: 1, plan: action.plan }],
                    },
                  ],
                };
              }
              if (
                action.kind !== 'move' ||
                action.index !== 1 ||
                action.to !== 0 ||
                call.request.guards[0].version !== 'draft'
              )
                throw Error('Wrong reviewed move');
              const after = 'The crossing.\r\n\r\n---\r\n\r\nThe winter ferry.';
              if (!call.token)
                return {
                  token: 'checked',
                  changes: [
                    {
                      id: 'opening',
                      title: 'Opening',
                      before: drafts[0].content,
                      after,
                      records: [],
                    },
                  ],
                };
              if (call.token !== 'checked') throw Error('Approval mismatch');
              drafts[0].content = after;
              drafts[0].disk_version = 'changed';
              return { documents: [drafts[0]], workspace };
            }
            case 'read_story_scenes':
              return {
                chapters: [
                  {
                    id: 'opening',
                    title: 'Opening',
                    body: drafts[0].content,
                    version: drafts[0].disk_version,
                    records: [],
                  },
                ],
                history: [],
              };
            case 'read_active_document':
              return drafts[0];
            case 'read_editorial': {
              // Exercise a real, version-matched highlight before sustained typing makes it stale.
              const raw = drafts[0].content;
              const hash = await window.crypto.subtle.digest(
                'SHA-256',
                new window.TextEncoder().encode(raw),
              );
              const version = Array.from(new Uint8Array(hash), (b) =>
                b.toString(16).padStart(2, '0'),
              ).join('');
              const quote = 'winter ferry';
              const start = raw.indexOf(quote);
              const end = start + quote.length;
              const source = {
                kind: 'manuscript',
                project_id: project.id,
                story_id: 'First',
                document_id: 'opening',
              };
              return {
                version: 'notebook',
                passes: [],
                planned_revisions: [],
                items: [
                  {
                    id: 'ferry',
                    kind: 'annotation',
                    annotation_type: 'highlight',
                    story_id: source.story_id,
                    document_id: source.document_id,
                    title: 'Opening image',
                    body: '',
                    category: '',
                    priority: 'normal',
                    status: 'open',
                    origin: 'author',
                    evidence: [],
                    dependencies: [],
                    anchor: {
                      source,
                      field: 'body',
                      version,
                      start,
                      end,
                      quote,
                      before: raw.slice(0, start),
                      after: raw.slice(end, end + 24),
                      title: 'Opening',
                    },
                  },
                ],
              };
            }
            case 'read_project_document':
              if (sample?.session && args.documentId !== 'opening') await blocked;
              return drafts.find(
                (d) =>
                  d.story_id === args.storyId && (!args.documentId || d.id === args.documentId),
              );
            case 'list_model_profiles':
              return { profiles: [], active_profile_id: null };
            case 'search_filters':
              return { stories: [], categories: [], statuses: [] };
            case 'recover_editor_draft':
              // Count private write starts only. A simulated bridge cannot time disk latency.
              if (sample && args.action === 'write') {
                const host = window as Window & {
                  checkpointStarts?: number[];
                  delayed?: CheckpointProbe;
                };
                const start = window.performance.now();
                host.checkpointStarts?.push(start);
                const probe = host.delayed;
                if (probe && probe.started === null) {
                  probe.started = start;
                  await new Promise<void>((resolve) => {
                    probe.release = resolve;
                  });
                  // The delayed payload must still be the first edit when it is acknowledged.
                  probe.firstIntact = args.draft?.content === drafts[0].content + 'a';
                  delete probe.release;
                } else if (probe) {
                  if (probe.release) probe.overtaken = true;
                  probe.latestIntact =
                    args.draft?.content === drafts[0].content + 'a'.repeat(probe.expectedKeys);
                }
              }
              return null;
            case 'save_batch':
              return { records: [], damaged: 0 };
            case 'read_world_tab':
              return details();
            case 'read_world_entry':
              if (
                args.guard?.expected_project_id !== project.id ||
                args.guard?.expected_root !== workspace.resolved_root
              )
                throw Error('World entry read lost its opened owner');
              return details();
            case 'search_story_memory': {
              // A paraphrase has no literal hit. Return a real source quote only after opt-in.
              const results =
                request?.semantic && request.query === 'navigation device'
                  ? [
                      {
                        anchor: anchor(false),
                        reason: 'Semantic match · cosine 0.61',
                        score: 610,
                        snippet: drafts[1].content,
                      },
                    ]
                  : request?.query === 'quartz'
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
                args.guard?.expected_project_id !== project.id ||
                args.guard?.expected_root !== workspace.resolved_root ||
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
  }, sample);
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

test('editor benchmark accepts typing before restoring 80 tabs', async ({ page }, info) => {
  test.skip(!info.config.metadata.editorBenchmark, 'Use npm run bench:editor');
  await memoryWorkspace(page, { blocks: 1, mark: '', entries: 1, session: true });
  await page.goto('/');
  const open = page.getByRole('button', { name: /^Continue writing/ });
  await expect(open).toBeVisible();
  await open.evaluate((el) =>
    el.addEventListener('click', () => window.performance.mark('open'), { once: true }),
  );
  await open.click();
  const editor = page.locator('.cm-content').first();
  await expect(editor).toContainText('winter ferry');
  await editor.focus();
  await page.keyboard.press('Home');
  await page.keyboard.type('X');
  await expect(editor).toContainText('XThe winter ferry');
  await expect(page.locator('.tabs > .tab')).toHaveCount(1);
  const first = await page.evaluate(() => {
    const time = window.performance.measure('first', 'open').duration;
    window.dispatchEvent(new window.Event('sw-resume-reads'));
    return time;
  });
  await expect(page.locator('.tabs > .tab')).toHaveCount(80);
  const total = await page.evaluate(() => window.performance.measure('all', 'open').duration);
  await expect(editor).toContainText('XThe winter ferry');
  console.log(
    '80 tabs, click to accepted input / all tabs (ms)',
    Math.round(first),
    Math.round(total),
  );
});

test('choose local meaning search with the keyboard and open the original wording', async ({
  page,
}) => {
  await memoryWorkspace(page);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await expect(page.locator('.cm-content').first()).toContainText('winter ferry');
  await page.keyboard.press('Control+Shift+f');
  await tabTo(page, page.getByLabel('Search project', { exact: true }));
  await page.keyboard.type('navigation device');
  await expect(page.getByText('No matching passages.')).toBeVisible();
  const meaning = page.getByRole('button', { name: 'Similar meaning' });
  await tabTo(page, meaning);
  await page.keyboard.press('Enter');
  await expect(meaning).toHaveAttribute('aria-pressed', 'true');
  await expect(page.getByText(/Semantic match/)).toBeVisible();
  await tabTo(page, page.getByRole('button', { name: /Manuscript Opening Second/ }));
  await page.keyboard.press('Enter');
  await expect
    .poll(() => page.evaluate(() => window.getSelection()?.toString()))
    .toBe('quartz compass');
});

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

/** The evidence route unmounts the fact panel, but private fields belong to the open project. */
test('returning from a manuscript quotation resumes the same world proposal', async ({ page }) => {
  await memoryWorkspace(page);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).click();
  await expect(page.locator('.cm-content').first()).toContainText('winter ferry');
  const openFact = async () => {
    await page.keyboard.press('Control+Shift+f');
    const field = page.getByLabel('Search project', { exact: true });
    await field.fill('quartz');
    await page.getByRole('button', { name: /Fact Harbor/ }).click();
    await expect(page.getByRole('article', { name: 'Cargo fact' })).toBeVisible();
  };
  await openFact();
  const draft = page.getByLabel('Fact predicate', { exact: true });
  await draft.pressSequentially('Port of origin');
  await expect(draft).toBeFocused();
  await page.getByLabel('Fact value', { exact: true }).fill('Cove');
  await page
    .getByRole('article', { name: 'Cargo fact' })
    .getByRole('button', { name: /Open source/ })
    .click();
  await expect(page.locator('.cm-content').first()).toContainText('quartz compass');
  await openFact();
  await expect(draft).toHaveValue('Port of origin');
  await expect(page.getByLabel('Fact value', { exact: true })).toHaveValue('Cove');
  await page.getByRole('button', { name: 'Discard proposal draft' }).click();
  await expect(draft).toHaveValue('');
});

/** A raw Windows newline consumes two source units but only one position in CodeMirror. */
test('chapter and story outline controls reach a Windows passage by keyboard', async ({ page }) => {
  await memoryWorkspace(page);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  const editor = page.locator('.cm-content').first();
  await expect(editor).toContainText('winter ferry');
  await tabTo(page, page.getByRole('button', { name: 'Open Opening', exact: true }).first());
  await page.keyboard.press('Enter');
  const outline = page.getByRole('button', { name: 'Story outline', exact: true });
  await tabTo(page, outline);
  await page.keyboard.press('Enter');
  const target = page.getByRole('button', { name: /The crossing/ });
  await tabTo(page, target);
  await page.keyboard.press('Enter');
  await expect(editor).toBeFocused();
  await expect
    .poll(() => page.evaluate(() => window.getSelection()?.toString()))
    .toBe('The crossing.');
  await expect(page.locator('.editor-toolbar .breadcrumb')).toContainText('Scene 2');
});

/** Verify the user-facing preview, cancellation, publication and refreshed active tab. */
test('review a scene reorder and adopt only the confirmed result', async ({ page }) => {
  await memoryWorkspace(page);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  const editor = page.locator('.cm-content').first();
  await expect(editor).toContainText('winter ferry');
  await page.getByRole('button', { name: 'Story outline', exact: true }).press('Enter');
  // Keyboard review must preserve an unfinished plan without applying it.
  await page.getByRole('button', { name: 'Details' }).nth(1).press('Enter');
  await page.getByLabel('Scene title').fill('Before the storm');
  await page.getByLabel('Scene year').fill('1205');
  await page.getByRole('button', { name: 'Review details' }).press('Enter');
  await expect(page.getByText(/Before the storm.*Year 1205/)).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.getByLabel('Scene title')).toHaveValue('Before the storm');
  await page.getByRole('button', { name: 'Cancel', exact: true }).press('Enter');
  await page.getByRole('button', { name: 'Organize' }).nth(1).press('Enter');
  await page.getByText('Review move', { exact: true }).press('Enter');
  await expect(page.getByText('Review scene change')).toBeVisible();
  await page.getByRole('button', { name: 'Cancel', exact: true }).press('Enter');
  await expect(editor.locator('.cm-line').first()).toHaveText('The winter ferry.');
  await page.getByText('Review move', { exact: true }).press('Enter');
  await page.getByRole('button', { name: 'Apply change' }).press('Enter');
  await expect(page.getByText('Scene change saved.')).toBeVisible();
  await page.getByRole('dialog').getByRole('button', { name: 'Close', exact: true }).press('Enter');
  await expect(editor.locator('.cm-line').first()).toHaveText('The crossing.');
});

/** Use actual pointer capture, hit testing and Escape. No native move may run without Apply. */
test('drag a scene to review its new position before saving', async ({ page }) => {
  await memoryWorkspace(page);
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  const firstLine = page.locator('.cm-content .cm-line').first();
  await expect(firstLine).toHaveText('The winter ferry.');
  await page.getByRole('button', { name: 'Story outline', exact: true }).press('Enter');
  const dialog = page.getByRole('dialog');
  const grip = dialog.locator('.scene-grip').nth(1);
  const first = dialog.locator('.scene-row').first();
  for (const action of ['escape', 'cancel', 'apply']) {
    await grip.hover();
    const bounds = (await first.boundingBox())!;
    await page.mouse.down();
    await page.mouse.move(bounds.x + 50, bounds.y + 4, { steps: 6 });
    await expect(first).toHaveAttribute('data-scene-drop', 'before');
    if (action === 'escape') {
      await page.keyboard.press('Escape');
      await page.mouse.up();
      await expect(grip).toBeVisible();
      await expect(first).not.toHaveAttribute('data-scene-drop');
      continue;
    }
    await page.mouse.up();
    await expect(dialog.getByText('Review scene change')).toBeVisible();
    await expect(firstLine).toHaveText('The winter ferry.');
    await dialog
      .getByRole('button', { name: action === 'cancel' ? 'Cancel' : 'Apply change' })
      .click();
  }
  await expect(dialog.getByText('Scene change saved.')).toBeVisible();
  await expect(firstLine).toHaveText('The crossing.');
});

/** Moving the viewport past an opener must keep code literal and nearby links interactive.
 * Paste through the browser's event boundary without reading the system clipboard. */
test('scroll past a long code fence, paste its closing line and undo', async ({ page }) => {
  await memoryWorkspace(page, {
    blocks: 100,
    mark: '’\r\n  ~~~~text\r\n',
    entries: 10,
    crlf: true,
    dense: true,
  });
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  const editor = page.locator('.cm-content').first();
  await expect(editor).toContainText('winter ferry');
  await editor.press('Control+End');
  await expect(editor).not.toContainText('winter ferry');
  await expect(editor.locator('.cm-md-code-block-text').last()).toHaveText('---');
  await expect(editor.locator('.cm-entity-link').last()).toHaveText('brown dog');
  await editor.evaluate((node) => {
    const clipboardData = new window.DataTransfer();
    clipboardData.setData('text/plain', '~~~~\r\n**After 😀**\r\n---');
    node.dispatchEvent(
      new window.ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }),
    );
  });
  await expect(editor.locator('.cm-md-bold')).toHaveText('After 😀');
  await expect(editor.locator('.cm-md-scene-break')).toHaveCount(1);
  await editor.press('Control+z');
  await expect(editor).not.toContainText('After 😀');
  await expect(editor.locator('.cm-md-scene-break')).toHaveCount(0);
  await editor.press('Control+Home');
  await expect(editor).toContainText('winter ferry');
});

/** A single native text insertion can otherwise expand into thousands of browser DOM
 * mutations before the editor sees the change. Catch a regression before it hangs the runner. */
test('bulk text input replaces the selection in one undoable transaction', async ({ page }) => {
  await memoryWorkspace(page, { blocks: 1, mark: '’', entries: 1, crlf: true });
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  const editor = page.locator('.cm-content').first();
  await expect(editor).toContainText('winter ferry');
  await editor.focus();
  await page.keyboard.press('Control+a');
  await page.evaluate(() => {
    document.addEventListener('beforeinput', (event) => {
      if (
        event.inputType === 'insertText' &&
        (event.data?.length ?? 0) > 10000 &&
        !event.defaultPrevented
      ) {
        event.preventDefault();
      }
    });
  });
  await page.keyboard.insertText('Across the inlet.\n'.repeat(12000) + 'Lantern 🌊');
  await expect(editor).toContainText('Lantern 🌊');
  await editor.press('Control+z');
  await expect(editor).toContainText('winter ferry');
});

// Reuse the exact same synthetic document and catalog, even in the CodeMirror-only control.
if (process.env.STORYWRITER_EDITOR_SCHEDULING) {
  for (const mode of ['minimal', 'standard', 'editorial'] as const) {
    test('editor scheduling ' + mode, async ({ page }, info) => {
      test.skip(!info.config.metadata.editorBenchmark, 'Use the performance configuration');
      await memoryWorkspace(page, {
        blocks: 2000,
        mark: '’',
        entries: 500,
        crlf: true,
        dense: true,
        variant: mode === 'editorial' ? 'editorial' : undefined,
      });
      await measureEditorScheduling(page, mode, info);
    });
  }
}

/** Keep machine timing out of the smoke suite. Duplicate the audit's frame proxy with
 * independent pages and a verified edit. The config repeats each case three times. */
for (const [blocks, mark, entries, position, endings, dense, variant] of [
  [500, "'", 1],
  [500, '’', 1],
  [2000, "'", 1],
  [2000, '’', 1],
  [500, "'", 500],
  // Keep the 200k manuscript and catalog fixed across position and newline comparisons.
  [2000, '’', 500, 'start', 'LF'],
  [2000, '’', 500, 'start', 'CRLF'],
  [2000, '’', 500, 'end', 'LF'],
  [2000, '’', 1, 'end', 'CRLF'],
  [2000, '’', 500, 'end', 'CRLF'],
  [2000, '’', 500, 'end', 'CRLF', true],
  [2000, '’', 500, 'end', 'CRLF', true, 'editorial'],
  [2000, '’', 500, 'end', 'CRLF', false, 'verified'],
  [2000, '’', 500, 'end', 'CRLF', true, 'verified'],
  [2000, '’', 500, 'end', 'CRLF', false, 'multiline'],
  [2000, '’', 500, 'end', 'CRLF', true, 'multiline'],
  [2000, '’', 500, 'end', 'CRLF', false, 'choices'],
  [2000, '’', 500, 'end', 'LF', false, 'single-line'],
  // Pair with the dense CRLF case, holding an actual idle checkpoint through every measured key.
  [2000, '’', 500, 'end', 'CRLF', true, 'checkpoint'],
] as const) {
  test(
    'editor benchmark ' +
      blocks +
      ' blocks ' +
      mark +
      ' ' +
      entries +
      ' entries' +
      (position ? ' ' + position + ' ' + endings + (dense ? ' dense' : '') : '') +
      (variant ? ' ' + variant : ''),
    async ({ page }, info) => {
      test.skip(!info.config.metadata.editorBenchmark, 'Use npm run bench:editor');
      await memoryWorkspace(page, {
        blocks,
        mark,
        entries,
        crlf: endings === 'CRLF',
        dense,
        variant,
      });
      await page.goto('/');
      await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
      const editor = page.locator('.cm-content').first();
      await expect(editor).toContainText('winter ferry');
      if (dense)
        await expect(editor.locator('.cm-entity-link[data-entry-id="entry0"]').first()).toHaveText(
          'brown dog',
        );
      if (variant === 'verified')
        await expect(editor.locator('.cm-entity-link[data-entry-id="entry1"]')).toHaveText(
          'winter ferry',
        );
      if (variant === 'choices')
        await expect(page.getByRole('region', { name: 'Unresolved mentions' })).toBeVisible();
      if (variant === 'editorial') {
        await page.getByRole('button', { name: 'Editorial workspace', exact: true }).press('Enter');
        await expect(editor.locator('.cm-editorial-highlight')).toHaveText('winter ferry');
      }
      await editor.focus();
      await page.keyboard.press(position === 'end' ? 'Control+End' : 'Control+Home');
      if (position === 'end' && variant !== 'single-line')
        await expect(editor).not.toContainText('winter ferry');
      // A sustained sample spans multiple protection deadlines without slowing normal runs.
      const requested = Number(process.env.STORYWRITER_EDITOR_KEYS);
      const count =
        Number.isInteger(requested) && requested > 0 && requested <= 1000
          ? requested
          : position
            ? 30
            : 100;
      // Measure the response and the second frame separately. Delayed frames alone cannot
      // distinguish expensive input handlers from a stalled compositor or a throttled browser.
      type Timing = { start: number; first: number; total: number };
      type Probe = typeof window & {
        interval: Promise<Timing>;
        checkpointStarts: number[];
        delayed?: CheckpointProbe;
        stalls: Array<{ start: number; duration: number }>;
      };
      await page.evaluate(() => {
        const host = window as Probe;
        host.stalls = [];
        host.checkpointStarts = [];
        new window.PerformanceObserver((list) => {
          for (const entry of list.getEntries())
            host.stalls.push({ start: entry.startTime, duration: entry.duration });
        }).observe({ entryTypes: ['longtask'] });
      });
      if (variant === 'checkpoint') {
        await page.evaluate((expectedKeys) => {
          (window as Probe).delayed = {
            expectedKeys,
            started: null,
            firstIntact: false,
            overtaken: false,
            latestIntact: false,
          };
        }, count + 5);
      }
      const timings: Timing[] = [];
      for (let i = 0; i < count + 5; i++) {
        await page.evaluate(() => {
          const host = window as Probe;
          host.interval = new Promise<Timing>((resolve) => {
            document.addEventListener(
              'keydown',
              () => {
                const start = window.performance.now();
                window.requestAnimationFrame(() => {
                  const first = window.performance.now() - start;
                  window.requestAnimationFrame(() =>
                    resolve({ start, first, total: window.performance.now() - start }),
                  );
                });
              },
              { once: true, capture: true },
            );
          });
        });
        await page.keyboard.press('a');
        const timing = await page.evaluate(() => (window as Probe).interval);
        if (variant === 'checkpoint' && i === 0) {
          // Wait outside the measured samples. The production idle timer initiates this write.
          await page.waitForFunction(() => !!(window as Probe).delayed?.release);
        }
        if (i >= 5) timings.push(timing);
      }
      let samplesDuringPendingWrite: number | undefined;
      if (variant === 'checkpoint') {
        const held = await page.evaluate(() => {
          const probe = (window as Probe).delayed;
          if (!probe?.release || probe.started === null) throw Error('Checkpoint was not held');
          const end = window.performance.now();
          probe.release();
          return { start: probe.started, end };
        });
        samplesDuringPendingWrite = timings.filter(
          (t) => t.start >= held.start && t.start + t.total <= held.end,
        ).length;
        expect(samplesDuringPendingWrite).toBe(count);
      }
      // A long wait between frames can dominate a sample even when input work was short.
      // Measure the two distributions separately while keeping the worst pair together.
      const firstFrames = timings.map((t) => t.first).sort((a, b) => a - b);
      const frameGaps = timings.map((t) => t.total - t.first).sort((a, b) => a - b);
      const samples = timings.map((t) => t.total);
      const worst = timings.reduce((a, b) => (a.total > b.total ? a : b));
      // Track full-run outliers, including stalls outside the worst individual keystroke.
      const checkpoints = await page.evaluate(() => (window as Probe).checkpointStarts);
      const withCheckpoint = timings.filter((t) =>
        checkpoints.some((at) => at >= t.start && at <= t.start + t.total),
      );
      const tasks = await page.evaluate(() => (window as Probe).stalls);
      const overlapping = tasks.filter(
        (t) => t.start < worst.start + worst.total && t.start + t.duration > worst.start,
      );
      await expect(editor).toContainText('a'.repeat(count + 5));
      if (variant === 'single-line')
        await expect(editor.locator('.cm-line').last()).toHaveText(
          new RegExp('a{' + (count + 5) + '}$'),
        );
      else if (position === 'end')
        await expect(editor.locator('.cm-line').last()).toHaveText('a'.repeat(count + 5));
      if (variant === 'checkpoint') {
        // The next idle write must protect all keys in the original raw CRLF document.
        await expect
          .poll(() => page.evaluate(() => (window as Probe).delayed))
          .toMatchObject({ firstIntact: true, latestIntact: true, overtaken: false });
      }
      samples.sort((a, b) => a - b);
      console.log(
        'EDITOR',
        JSON.stringify({
          words: blocks * 100,
          mark,
          entries,
          position: position ?? 'start',
          endings: endings ?? 'LF',
          dense: !!dense,
          variant: variant ?? 'standard',
          run: info.repeatEachIndex + 1,
          n: samples.length,
          p50: samples[Math.ceil(samples.length * 0.5) - 1],
          p95: samples[Math.ceil(samples.length * 0.95) - 1],
          max: samples[samples.length - 1],
          firstFrameP95: firstFrames[Math.ceil(samples.length * 0.95) - 1],
          frameGapP95: frameGaps[Math.ceil(samples.length * 0.95) - 1],
          checkpointStarts: checkpoints.length,
          samplesDuringCheckpointStart: withCheckpoint.length,
          samplesDuringPendingWrite,
          maxDuringCheckpointStart: Math.max(0, ...withCheckpoint.map((t) => t.total)),
          worstIncludesCheckpointStart: withCheckpoint.includes(worst),
          inputDelaysOver100ms: timings.filter((t) => t.first > 100).length,
          frameGapsOver100ms: timings.filter((t) => t.total - t.first > 100).length,
          longTasks: tasks.length,
          worstFirstFrame: worst.first,
          worstFrameGap: worst.total - worst.first,
          worstLongTask: Math.max(0, ...overlapping.map((task) => task.duration)),
        }),
      );
    },
  );
}

/** Exercise the real menu and the native dialog focus boundary on a small writing window. */
test('keyboard File workflows isolate private choices and restore focus', async ({ page }) => {
  await memoryWorkspace(page);
  await page.setViewportSize({ width: 760, height: 560 });
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await expect(page.locator('.cm-content').first()).toContainText('winter ferry');
  const menu = page.getByRole('menuitem', { name: 'File', exact: true });
  const dialog = page.getByRole('dialog');
  for (const action of [
    'Export project content',
    'Import clean files',
    'Compile manuscript',
    'Export project content',
  ]) {
    await menu.press('Enter');
    await page.locator('.mbar-item').filter({ hasText: action }).press('Enter');
    await expect(dialog).toBeVisible();
    if (action === 'Export project content') {
      const world = dialog.getByRole('checkbox', { name: 'World entries' });
      await expect(world).not.toBeChecked();
      await expect(dialog.getByLabel('Export folder')).toHaveValue('');
      await world.press('Space');
      await expect(world).toBeChecked();
      await dialog.getByLabel('Export folder').fill('/private-location');
      await dialog.getByRole('button', { name: 'Review export' }).press('Tab');
      await expect(dialog.getByRole('button', { name: 'Dismiss' })).toBeFocused();
      await page.keyboard.press('Shift+Tab');
      await expect(dialog.getByRole('button', { name: 'Review export' })).toBeFocused();
    }
    if (action === 'Compile manuscript') {
      await expect(dialog.getByLabel('Format')).toBeEnabled();
      const review = dialog.getByRole('button', { name: 'Review manuscript' });
      await expect(review).toBeEnabled();
      await review.press('Tab');
      await expect(dialog.getByRole('button', { name: 'Close compilation' })).toBeFocused();
      await page.keyboard.press('Shift+Tab');
      await expect(review).toBeFocused();
    }
    if (action === 'Import clean files') {
      await dialog.getByRole('button', { name: 'Close', exact: true }).press('Tab');
      await expect(dialog.getByRole('button', { name: 'Dismiss' })).toBeFocused();
    }
    await expect
      .poll(() =>
        dialog.evaluate(
          (node) => node.scrollWidth <= node.clientWidth && node.scrollHeight <= node.clientHeight,
        ),
      )
      .toBe(true);
    await page.keyboard.press('Control+k');
    await expect(page.getByPlaceholder('Type a command…')).toHaveCount(0);
    await page.keyboard.press('Escape');
    await expect(dialog).toHaveCount(0);
    await expect(menu).toBeFocused();
  }
});

/** The daily schedule can be inspected on a small screen without authorizing any copies. */
test('review daily backups by keyboard without choosing a destination', async ({ page }) => {
  await memoryWorkspace(page);
  await page.setViewportSize({ width: 760, height: 560 });
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await expect(page.locator('.cm-content').first()).toContainText('winter ferry');
  const menu = page.getByRole('menuitem', { name: 'File', exact: true });
  await menu.press('Enter');
  await page.locator('.mbar-item').filter({ hasText: 'Back up or restore' }).press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Back up this project' });
  await dialog.getByText('Daily backups · Off').press('Enter');
  const enable = dialog.getByRole('button', { name: /Enable daily backups/ });
  await expect(enable).toBeVisible();
  await expect(enable).toBeDisabled();
  await expect(dialog.getByText(/Overdue copies run/)).toBeVisible();
  expect(await dialog.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
  await page.keyboard.press('Escape');
  await expect(dialog).toHaveCount(0);
  await expect(menu).toBeFocused();
});

/** Exercise native keyboard focus and raw activation on the last bounded outline page. */
test('reach a distant scene with the keyboard', async ({ page }) => {
  await memoryWorkspace(page, { blocks: 125, mark: '’', entries: 1 });
  await page.goto('/');
  await page.getByRole('button', { name: /^Continue writing/ }).press('Enter');
  await expect(page.locator('.cm-content').first()).toContainText('winter ferry');
  await page.getByRole('button', { name: 'Story outline', exact: true }).press('Enter');
  await expect(page.locator('.scene-jump')).toHaveCount(50);
  await page.getByRole('button', { name: 'Last page' }).press('Enter');
  await expect(page.locator('.scene-jump').last()).toBeFocused();
  await expect(page.locator('.scene-jump').last().locator('span')).toHaveText('125');
  await page.keyboard.press('Enter');
  await expect(page.locator('.story-outline')).toHaveCount(0);
  await expect(page.locator('.cm-content').first()).toBeFocused();
});
