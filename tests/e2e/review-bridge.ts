/** Isolated desktop IPC fixture for author-facing writing and review controls. */
import type { Page } from '@playwright/test';

/** Keep service calls and project writes entirely in the browser for this smoke test. */
export async function installReviewBridge(
  page: Page,
  scenario: 'single' | 'partial' | 'repeat' | 'blank' | 'echo' | 'startup' | 'mixed' = 'single',
  appearance?: {scale: number; theme: string; projectName: string},
) {
  await page.addInitScript(({scenario, appearance}) => {
    const project = {
      id: 'project',
      project_id: 'project',
      name: appearance?.projectName ?? 'Review project',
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
      content:
        scenario === 'echo'
          ? 'The ferry bell rang. Mara took the oars.'
          : scenario === 'blank'
            ? ''
            : 'The bell rang quickly.' + (scenario === 'repeat' ? '\r\nMara shook her head.' : ''),
      word_count: 4,
      scene_count: 1,
      last_saved_at: null,
      disk_version: 'initial',
    };
    const workspace = {
      project_id: 'project',
      project_name: project.name,
      root_path: project.path,
      ...(appearance ? {resolved_root: project.path} : {}),
      active_story_id: 'story',
      active_document_id: 'chapter',
      stories: [story],
      documents: [{ ...draft, id: 'chapter', kind: 'chapter', display_order: 0, status: 'draft' }],
      // Render a category with its own disclosure, entry, and adjacent actions in the layout suite.
      world_entries: appearance ? [{
        id:'place', category_id: 'places', name:'Dock', status:'draft', pinned:false, summary:'',
      }] : [],
      world_categories: appearance ? [{
        id:'places', name:'Place', plural_name:'Places', default_open:true, icon_key:'scroll',
      }] : [],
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
    // Cancelling a queued approval must leave a different chapter's active reply pending.
    const releases = new Map<string, () => void>();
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
              workflow?: string;
              input?: { max_words: number; include_following: boolean };
              selection?: { start: number; end: number; text: string };
            };
            execution?: { profile_id: string; operation_id: string };
            operationId?: string;
            event?: string;
            action?: string;
            draft?: { content: string };
          } = {},
        ) => {
          requests.push(command);
          switch (command) {
            case 'plugin:event|listen':
              if (scenario === 'startup' && args.event === 'tauri://close-requested' &&
                  !window.sessionStorage.getItem('closeReady')) throw new Error('private-close-canary');
              return 1;
            case 'get_settings':
              // Keep saves explicit so background timers cannot mask a keyboard action.
              return {
                settings: {
                  ai_endpoint_url: '',
                  active_theme: 'dark',
                  last_project_path: null,
                  values: {
                    'general.autosave': 'manual',
                    'privacy.localOnly': false,
                    ...(appearance ? {
                      'appearance.uiScale': appearance.scale,
                      'appearance.theme': appearance.theme,
                    } : {}),
                  },
                },
                warnings: [],
              };
            case 'list_recent_projects':
              if (scenario === 'startup' && !window.sessionStorage.getItem('recentsReady'))
                throw new Error('private-recents-canary');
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
              // An unrelated tested profile must never stand in for the chosen destination.
              if (scenario === 'mixed') return {
                profiles: [profile, { ...profile, id: 'new', name: 'Draft model',
                  model_name: 'Unverified model', compatibility_status: 'untested' }],
                active_profile_id: 'new',
              };
              return { profiles: [profile], active_profile_id: 'local' };
            case 'manage_ai_capture':
              return { enabled: false, location: 'Temporary diagnostics', expires_at: null };
            case 'prepare_ai_operation':
              return {
                ...(args.request?.workflow === 'continue' && {
                  continuation: {
                    max_words: args.request.input?.max_words,
                    include_following: args.request.input?.include_following,
                  },
                  selection: {
                    selected: '',
                    excerpt: '[cursor]',
                    before_bytes: 0,
                    after_bytes: 0,
                    needs_choice: false,
                  },
                }),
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
            case 'continue_from_cursor': {
              if (args.execution?.profile_id !== 'local') throw new Error('Missing approval');
              const range = args.request?.selection;
              if (!range || range.text || range.start !== range.end)
                throw new Error('Expected a cursor');
              const edit = {
                id: 'insertion',
                rangeStart: range.start,
                rangeEnd: range.start,
                status: 'pending',
                originalText: '',
                replacementText:
                  scenario === 'blank'
                    ? 'Silence.'
                    : scenario === 'echo'
                      ? 'A thick fog clung to the water. \n\nMara took the oars. '
                      : range.start === 4
                        ? 'brass '
                        : ' Then silence.',
              };
              return {
                parsed_response: {
                  workflow: 'continue',
                  status: 'success',
                  user_visible_text: 'Draft prepared.',
                  warnings: [],
                  errors: [],
                  metadata: {},
                },
                suggestion: {
                  ...edit,
                  workflow: 'continue',
                  title: 'Continue from cursor',
                  hunks: [edit],
                },
                prepared_request: { active_document: draft, context_plan: null },
                retrieval_steps: [],
              };
            }
            case 'ask_assistant_chat_with_progress': {
              if (args.execution?.profile_id !== 'local') throw new Error('Missing approval');
              calls++;
              // The second response ends just before an existing period in the manuscript.
              const edit =
                scenario === 'repeat'
                  ? { ...hunk, replacementText: 'tolled once. Mara shook her head' }
                  : calls === 2
                    ? { ...hunk, replacementText: 'tolled once.' }
                    : hunk;
              const changes =
                scenario === 'partial'
                  ? [
                      {
                        ...hunk,
                        id: 'name',
                        rangeStart: 4,
                        rangeEnd: 8,
                        originalText: 'bell',
                        replacementText: 'chime',
                      },
                      edit,
                    ]
                  : [edit];
              // Stop resolves the first call with a deliberately late proposal.
              if (scenario === 'single' && calls === 1)
                await new Promise<void>((resolve) => {
                  releases.set(args.execution!.operation_id, resolve);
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
                  hunks: changes,
                },
                workspace,
              };
            }
            case 'cancel_ai_operation':
              if (args.operationId) {
                releases.get(args.operationId)?.();
                releases.delete(args.operationId);
              }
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
  }, {scenario, appearance});
}
