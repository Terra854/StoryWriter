/** Exercises local approval, expiry and disclosure with an isolated Tauri bridge. */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';

import { invokeCommand } from '../../shared/api/tauriClient';
import { AiOperationSession, AiPreviewCancelled, type AiScope } from './ai-operation';
import { createOpenDocumentTab } from '../editor/multiple-document-tabs.store';
import { AiOperationReview } from './context-selection-transparency';
import { askAssistantChat } from './assistant-chat.api';
import { rewriteSelection } from './selection-ai-actions.api';
import { runContinuityAudit } from '../continuity/continuity-audit.api';
import { saveModelProfile } from './model-connection-profiles.api';
import { createDefaultModelProfileDraft } from './model-connection-profiles.store';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));

/** A controlled response never needs a desktop process or an inference service. */
const bridge = vi.mocked(invokeCommand);
const doc = {
  storyId: 'story',
  documentId: 'chapter',
  title: 'Open draft',
  content: 'Draft.',
  wordCount: 1,
  sceneCount: 1,
};

/** Keep test data structurally identical to the proposed command envelopes. */
function installBridge(ttl = 300000) {
  bridge.mockImplementation(async (command, args) => {
    if (command === 'manage_ai_capture')
      return { enabled: false, location: 'Local traces', expires_at: null };
    if (command === 'cancel_ai_operation') return 'cancelled';
    if (command !== 'prepare_ai_operation') return { completed: true };
    const request = args?.request as {
      operation_id: string;
      profile_id: string;
      scope: { mode: string; revision: number };
    };
    const pin = { document_id: 'pin', title: 'Reference', reason: 'Pinned context' };
    const active = { document_id: 'chapter', title: 'Open draft', reason: 'Current target' };
    const restricted = request.scope.mode === 'active';
    return {
      execution: {
        version: 1,
        operation_id: request.operation_id,
        preview_id: 'preview-' + request.scope.revision,
        profile_id: request.profile_id,
        scope_revision: request.scope.revision,
        route: 'direct',
      },
      expires_in_ms: ttl,
      destination: 'http://profile.test/v1',
      model: 'Example model',
      context_limit: 4096,
      settings: { temperature: 0.30000001192092896, sampling_mode: 'editing' },
      budget: { input_tokens: 123, output_tokens: 256, margin: 205, shortfall: 0, estimated: true },
      included: restricted ? [active] : [active, pin],
      omitted: restricted ? [pin] : [],
      routes: ['direct'],
      blockers: restricted ? ['Required pin excluded'] : [],
    };
  });
}

afterEach(() => {
  bridge.mockReset();
  vi.useRealTimers();
});

/** Review and execution use the exact same snapshots across all entry points. */
it.each(['chat', 'rewrite', 'continuity'])(
  'approves one pinned %s request with the keyboard',
  async (workflow) => {
    installBridge();
    const session = new AiOperationSession();
    render(<AiOperationReview session={session} />);
    const input = {
      storyId: 'story',
      documentId: 'chapter',
      loadedDocument: doc,
      aiOperation: session.bind('tab-a', 'local'),
    };
    const started = () =>
      workflow === 'chat'
        ? askAssistantChat('project', { ...input, question: 'Which edits?' })
        : workflow === 'rewrite'
          ? rewriteSelection('project', {
              ...input,
              selection: { start: 0, end: 5, text: 'Draft' },
            })
          : runContinuityAudit('project', input);
    let pending!: Promise<unknown>;
    await act(async () => {
      pending = started();
    });
    expect(screen.getByRole('dialog', { name: 'Review AI request' })).toBeInTheDocument();
    expect(screen.getByText(/temperature 0\.3 · sampling mode editing/)).toBeVisible();
    expect(screen.getByText(/http:\/\/profile.test\/v1/)).toBeInTheDocument();
    expect(screen.getByText(/0.3/)).toBeInTheDocument();
    expect(screen.getByText('Required pin excluded')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Approve and send' })).toBeDisabled();
    const scope = screen.getByLabelText('Allowed context');
    scope.focus();
    expect(scope).toHaveFocus();
    fireEvent.change(scope, { target: { value: 'project' } });
    const submit = await screen.findByRole('button', { name: 'Approve and send' });
    await waitFor(() => expect(submit).toBeEnabled());
    expect(
      bridge.mock.calls.every(([command]) =>
        ['prepare_ai_operation', 'manage_ai_capture', 'cancel_ai_operation'].includes(command),
      ),
    ).toBe(true);
    submit.focus();
    expect(submit).toHaveFocus();
    await act(async () => {
      fireEvent.click(submit);
      await pending;
    });
    const prepares = bridge.mock.calls.filter(([name]) => name === 'prepare_ai_operation');
    expect(prepares).toHaveLength(2);
    const request = prepares[1][1]?.request as { operation_id: string; input: unknown };
    const sends = bridge.mock.calls.filter(([name]) =>
      ['ask_assistant_chat_with_progress', 'rewrite_selection', 'run_continuity_audit'].includes(
        name,
      ),
    );
    expect(sends).toHaveLength(1);
    expect(sends[0][1]).toEqual({
      request: request.input,
      execution: expect.objectContaining({
        version: 1,
        operation_id: request.operation_id,
        profile_id: 'local',
        route: 'direct',
      }),
    });
  },
);

/** A timed-out preview retains the pending request without sending or silently renewing it. */
it('requires a new local preview after expiry and cancels without dispatch', async () => {
  vi.useFakeTimers();
  installBridge(300000);
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} />);
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = askAssistantChat('project', {
      ...doc,
      question: 'Retain me',
      aiOperation: session.bind('tab-a', 'local'),
    }).catch((error) => error);
  });
  await act(async () => {
    vi.advanceTimersByTime(300000);
  });
  expect(screen.getByText(/preview expired/i)).toBeInTheDocument();
  await act(async () => {
    fireEvent.click(screen.getByRole('button', { name: 'Refresh preview' }));
  });
  expect(bridge.mock.calls.filter(([name]) => name === 'prepare_ai_operation')).toHaveLength(2);
  await act(async () => {
    fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
    await pending;
  });
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(bridge.mock.calls.some(([name]) => name === 'ask_assistant_chat_with_progress')).toBe(
    false,
  );
});

/** Draft state must not leak a stale password on keep or clear. */
it.each(['keep', 'clear'] as const)(
  'omits credential input when saving with %s',
  async (credentialAction) => {
    bridge.mockResolvedValue({});
    await saveModelProfile({
      ...createDefaultModelProfileDraft(),
      credentialAction,
      api_key: 'discard-me',
    });
    expect(JSON.stringify(bridge.mock.calls)).not.toContain('discard-me');
    expect(bridge).toHaveBeenCalledWith(
      'save_model_profile',
      expect.objectContaining({ credentialAction }),
    );
  },
);

/** Changing defaults after submit must not redirect an approved in-flight operation. */
it('pins the first model while another tab prepares a different profile', async () => {
  installBridge();
  const session = new AiOperationSession();
  const handler = bridge.getMockImplementation()!;
  let finish!: () => void;
  const stalled = new Promise<void>((resolve) => {
    finish = resolve;
  });
  bridge.mockImplementation(async (command, args) => {
    if (command === 'ask_assistant_chat_with_progress') await stalled;
    return handler(command, args);
  });
  const first = askAssistantChat('project', {
    ...doc,
    question: 'First',
    aiOperation: session.bind('first', 'local'),
  });
  await waitFor(() => expect(session.snapshot()?.preview).toBeDefined());
  const review = session.snapshot()!;
  session.refresh(review.id, { ...review.scope, mode: 'selected', document_ids: ['pin'] });
  await waitFor(() => expect(session.snapshot()?.preview?.blockers).toEqual([]));
  const approved = session.snapshot()!;
  const submitted = session.approve(approved.id, 'direct');
  await session.approve(approved.id, 'direct');
  const second = askAssistantChat('project', {
    ...doc,
    documentId: 'other',
    question: 'Second',
    aiOperation: session.bind('second', 'alternate'),
  }).catch((error) => error);
  await waitFor(() => expect(session.snapshot()?.preview?.execution.profile_id).toBe('alternate'));
  finish();
  await Promise.all([first, submitted]);
  const sends = bridge.mock.calls.filter(
    ([command]) => command === 'ask_assistant_chat_with_progress',
  );
  expect(sends).toHaveLength(1);
  expect(sends[0][1]?.execution).toEqual(approved.preview?.execution);
  expect(session.snapshot()?.preview?.execution.profile_id).toBe('alternate');
  session.dispose();
  await second;
});
/** Consent covers only operational fields. A failed purge must remain visible. */
it('shows the capture boundary and reports failed cleanup', async () => {
  installBridge();
  const handler = bridge.getMockImplementation()!;
  bridge.mockImplementation(async (command, args) => {
    if (command === 'manage_ai_capture' && args?.action === 'purge') throw new Error('disk');
    if (command === 'manage_ai_capture' && args?.action === 'enable')
      return {
        enabled: true,
        location: 'Local traces',
        expires_at: Math.floor(Date.now() / 1000) + 300,
      };
    return handler(command, args);
  });
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} />);
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = askAssistantChat('project', {
      ...doc,
      question: 'Ask',
      aiOperation: session.bind('tab', 'local'),
    }).catch((error) => error);
  });
  fireEvent.click(screen.getByText('Local diagnostics'));
  expect(screen.getByText(/workflow and status only/i)).toBeInTheDocument();
  expect(screen.getByText(/Local traces/)).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Enable raw capture for 5 minutes' }));
  expect(await screen.findByText(/Expires /)).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Purge captures' }));
  expect(await screen.findByText(/Purge failed/)).toBeInTheDocument();
  await act(async () => {
    session.dispose();
    await pending;
  });
});
/** Closing a tab cancels every workflow through Rust and invalidates late results. */
it.each(['chat', 'rewrite', 'continuity'] as const)(
  'stops %s when its owning tab closes',
  async (workflow) => {
    installBridge();
    const handler = bridge.getMockImplementation()!;
    let finish!: () => void;
    const stalled = new Promise<void>((resolve) => {
      finish = resolve;
    });
    bridge.mockImplementation(async (command, args) => {
      if (
        ['ask_assistant_chat_with_progress', 'rewrite_selection', 'run_continuity_audit'].includes(
          command,
        )
      )
        await stalled;
      return handler(command, args);
    });
    const session = new AiOperationSession();
    const input = {
      storyId: 'story',
      documentId: 'chapter',
      loadedDocument: doc,
      aiOperation: session.bind('tab-a', 'local'),
    };
    const pending = (
      workflow === 'chat'
        ? askAssistantChat('project', { ...input, question: 'Any edits?' })
        : workflow === 'rewrite'
          ? rewriteSelection('project', {
              ...input,
              selection: { start: 0, end: 5, text: 'Draft' },
            })
          : runContinuityAudit('project', input)
    ).catch((error) => error);
    await waitFor(() => expect(session.snapshot()?.preview).toBeDefined());
    const preview = session.snapshot()!;
    session.refresh(preview.id, { ...preview.scope, mode: 'project' });
    await waitFor(() => expect(session.snapshot()?.preview?.blockers).toEqual([]));
    const id = session.snapshot()!.id;
    const sent = session.approve(id, 'direct');
    await waitFor(() => expect(session.progressSnapshot().get('tab-a')?.operationId).toBe(id));
    session.reconcile([]);
    expect(bridge).toHaveBeenCalledWith('cancel_ai_operation', { operationId: id });
    finish();
    await sent;
    expect(await pending).toBeInstanceOf(Error);
    expect(session.progressSnapshot().size).toBe(0);
  },
);
/** A profile with splitting enabled must still let the author choose a feasible direct call. */
it('preserves an explicit route through a scope refresh and requires approval', async () => {
  installBridge();
  const handler = bridge.getMockImplementation()!;
  bridge.mockImplementation(async (command, args) => {
    const result = await handler(command, args);
    if (command !== 'prepare_ai_operation') return result;
    const prepared = result as { execution: Record<string, unknown> };
    return {
      ...prepared,
      routes: ['automatic', 'direct'],
      execution: { ...prepared.execution, route: 'automatic' },
    };
  });
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} />);
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = askAssistantChat('project', {
      ...doc,
      question: 'Ask',
      aiOperation: session.bind('tab', 'local'),
    });
  });
  fireEvent.change(screen.getByLabelText('Processing route'), { target: { value: 'direct' } });
  expect(screen.getByRole('button', { name: 'Approve and send' })).toBeDisabled();
  fireEvent.change(screen.getByLabelText('Allowed context'), { target: { value: 'project' } });
  await waitFor(() => expect(screen.getByLabelText('Processing route')).toHaveValue('direct'));
  expect(bridge.mock.calls.some(([name]) => name === 'ask_assistant_chat_with_progress')).toBe(
    false,
  );
  await act(async () => {
    fireEvent.click(screen.getByRole('button', { name: 'Approve and send' }));
    await pending;
  });
  const sent = bridge.mock.calls.find(([name]) => name === 'ask_assistant_chat_with_progress');
  expect(sent?.[1]?.execution).toMatchObject({ route: 'direct', scope_revision: 2 });
});
/** Direct and section planning use different prompts. A rendered deficit blocks both
 * the button and a keyboard/programmatic approval, even if no blocker was returned. */
it('displays the selected first request cost and refuses an unfunded direct reply', async () => {
  installBridge();
  const handler = bridge.getMockImplementation()!;
  bridge.mockImplementation(async (command, args) => {
    const result = await handler(command, args);
    if (command !== 'prepare_ai_operation') return result;
    const prepared = result as { execution: Record<string, unknown> };
    const budget = {
      input_tokens: 3100,
      output_tokens: 600,
      minimum_output: 512,
      preferred_output: 4096,
      instruction_tokens: 2500,
      target: { title: 'Open draft', story_id: 'story', document_id: 'chapter' },
      margin: 205,
      shortfall: 0,
      estimated: true,
      phase: 'sections',
    };
    return {
      ...prepared,
      execution: { ...prepared.execution, route: 'automatic' },
      routes: ['automatic', 'direct'],
      blockers: [],
      budget,
      direct_budget: {
        ...budget,
        phase: 'contract',
        input_tokens: 4100,
        output_tokens: 0,
        shortfall: 721,
      },
    };
  });
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} />);
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = askAssistantChat('project', {
      ...doc,
      question: 'Rewrite the chapter',
      aiOperation: session.bind('tab', 'local'),
    });
  });
  expect(screen.getByText('First request · Section plan')).toBeInTheDocument();
  expect(screen.getByText(/Target · Open draft · story\/chapter/)).toBeInTheDocument();
  expect(screen.getByText(/Estimated input 3100 · Output 600/)).toBeInTheDocument();
  const route = screen.getByLabelText('Processing route');
  fireEvent.change(route, { target: { value: 'direct' } });
  expect(screen.getByText('First request · Rewrite plan')).toBeInTheDocument();
  expect(screen.getByText(/Short by 721 tokens/)).toBeInTheDocument();
  const send = screen.getByRole('button', { name: 'Approve and send' });
  expect(send).toBeDisabled();
  await session.approve(session.snapshot()!.id, 'direct');
  expect(bridge.mock.calls.some(([name]) => name === 'ask_assistant_chat_with_progress')).toBe(
    false,
  );
  fireEvent.change(route, { target: { value: 'automatic' } });
  await act(async () => {
    fireEvent.click(send);
    await pending;
  });
});

/** An oversized target cannot silently switch a previously selected direct request to splitting. */
it('blocks a stale direct choice and requires explicit splitting when the new scope no longer fits', async () => {
  installBridge();
  const handler = bridge.getMockImplementation()!;
  bridge.mockImplementation(async (command, args) => {
    const result = await handler(command, args);
    if (command !== 'prepare_ai_operation') return result;
    const prepared = result as {
      execution: Record<string, unknown>;
      budget: Record<string, unknown>;
    };
    const large = prepared.execution.scope_revision === 2;
    return {
      ...prepared,
      execution: { ...prepared.execution, route: 'automatic' },
      routes: large ? ['automatic'] : ['automatic', 'direct'],
      budget: { ...prepared.budget, shortfall: large ? 132 : 0 },
    };
  });
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} />);
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = askAssistantChat('project', {
      ...doc,
      question: 'Ask',
      aiOperation: session.bind('tab', 'local'),
    });
  });
  fireEvent.change(screen.getByLabelText('Processing route'), { target: { value: 'direct' } });
  fireEvent.change(screen.getByLabelText('Allowed context'), { target: { value: 'project' } });
  expect(await screen.findByText(/Short by 132 tokens/)).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Approve and send' })).toBeDisabled();
  fireEvent.change(screen.getByLabelText('Processing route'), { target: { value: 'automatic' } });
  expect(screen.getByText(/Route · Automatic/)).toBeInTheDocument();
  await act(async () => {
    fireEvent.click(screen.getByRole('button', { name: 'Approve and send' }));
    await pending;
  });
  expect(
    bridge.mock.calls.find(([name]) => name === 'ask_assistant_chat_with_progress')?.[1]?.execution,
  ).toMatchObject({ route: 'automatic' });
});

/** Duplicate local IDs are ordinary, so a selection must carry the complete source owner. */
it('selects, excludes and pins a same-ID chapter without silently granting project permission', async () => {
  installBridge();
  const handler = bridge.getMockImplementation()!;
  const source = { project_id: 'p', kind: 'manuscript', story_id: 'b', document_id: 'chapter' };
  bridge.mockImplementation(async (command, args) => {
    const base = await handler(command, args);
    if (command !== 'prepare_ai_operation') return base;
    return {
      ...(base as object),
      included: [
        {
          source: { ...source, story_id: 'story' },
          story_name: 'First',
          title: 'Opening',
          document_id: 'chapter',
          reason: 'active',
        },
      ],
      omitted: [
        {
          source,
          story_name: 'Second',
          title: 'Opening',
          document_id: 'chapter',
          reason: 'outside scope',
        },
      ],
      blockers: [],
    };
  });
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} viewpoints={[{ id: 'lyra', name: 'Lyra' }]} />);
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = askAssistantChat('project', {
      ...doc,
      question: 'Where?',
      aiOperation: session.bind('tab', 'local'),
    }).catch((error) => error);
  });
  const latest = () =>
    bridge.mock.calls.filter(([cmd]) => cmd === 'prepare_ai_operation').pop()?.[1]?.request;
  fireEvent.change(screen.getByLabelText('Allowed context'), { target: { value: 'selected' } });
  fireEvent.click(await screen.findByRole('checkbox', { name: 'Include Second · Opening' }));
  expect(latest()).toMatchObject({
    scope: { mode: 'selected', source_keys: [source], document_ids: [] },
  });
  await waitFor(() =>
    expect(screen.getByRole('checkbox', { name: 'Include Second · Opening' })).toHaveFocus(),
  );
  fireEvent.click(await screen.findByRole('checkbox', { name: 'Pin Second · Opening' }));
  expect(latest()).toMatchObject({ scope: { pinned_sources: [source] } });
  fireEvent.click(await screen.findByRole('checkbox', { name: 'Exclude Second · Opening' }));
  expect(latest()).toMatchObject({
    scope: { excluded_sources: [source], pinned_sources: [source] },
  });
  fireEvent.change(await screen.findByLabelText('Evidence mode'), { target: { value: 'scene' } });
  expect(screen.getByRole('button', { name: 'Approve and send' })).toBeDisabled();
  expect(screen.getByRole('button', { name: 'Apply scene' })).toBeDisabled();
  fireEvent.change(await screen.findByLabelText('Scene year'), { target: { value: '5' } });
  fireEvent.change(screen.getByLabelText('Viewpoint'), { target: { value: 'lyra' } });
  fireEvent.click(screen.getByRole('button', { name: 'Apply scene' }));
  await waitFor(() =>
    expect(latest()).toMatchObject({
      scope: { temporal: { mode: 'scene', cutoff: 5, viewpoint_id: 'lyra' } },
    }),
  );
  expect(
    bridge.mock.calls.some(([command]) => command === 'ask_assistant_chat_with_progress'),
  ).toBe(false);
  await act(async () => {
    session.dispose();
    await pending;
  });
});

/** Approval changes the active interpretation, while renewals and provisional changes cannot. */
it('publishes stable per-tab interpretation snapshots only on approval', async () => {
  installBridge();
  const session = new AiOperationSession();
  const notify = vi.fn();
  const unsubscribe = session.interpretationSubscribe(notify);
  const initial = session.interpretationSnapshot();
  const submit = async (mode: 'project' | 'story') => {
    const pending = askAssistantChat('project', {
      ...doc,
      question: 'Question',
      aiOperation: session.bind('tab', 'local'),
    });
    await waitFor(() => expect(session.snapshot()?.preview).toBeDefined());
    const review = session.snapshot()!;
    session.refresh(review.id, { ...review.scope, mode });
    await waitFor(() => expect(session.snapshot()?.preview).toBeDefined());
    await session.approve(session.snapshot()!.id, 'direct');
    await pending;
  };
  await submit('project');
  const first = session.interpretationSnapshot();
  expect(first).not.toBe(initial);
  expect(first.get('tab')).toContain('project');
  await submit('project');
  expect(session.interpretationSnapshot()).toBe(first);
  await submit('story');
  expect(session.interpretationSnapshot()).not.toBe(first);
  expect(notify).toHaveBeenCalledTimes(2);
  unsubscribe();
  session.dispose();
  expect(session.interpretationSnapshot().size).toBe(0);
});

/** Give both stories the same local chapter slug, plus a note whose ID also collides. */
const sibling = { ...doc, storyId: 'sibling', title: 'Hidden chapter', content: 'private before' };
const siblingOwner = {
  project_id: 'p',
  kind: 'manuscript' as const,
  story_id: sibling.storyId,
  document_id: sibling.documentId,
};
const noteOwner = {
  project_id: 'p',
  kind: 'world_entry' as const,
  story_id: null,
  document_id: sibling.documentId,
};
const targetTab = createOpenDocumentTab(doc);
const siblingTab = createOpenDocumentTab(sibling);
const noteTab = createOpenDocumentTab({
  kind: 'worldEntry',
  entryId: doc.documentId,
  title: 'Notes',
  content: 'Hidden note',
});

/** Simulate the native catalog independently of which drafts happened to be open. */
async function prepareSiblingReview(open = true) {
  installBridge();
  const handler = bridge.getMockImplementation()!;
  bridge.mockImplementation(async (command, args) => {
    const response = await handler(command, args);
    if (command !== 'prepare_ai_operation') return response;
    const { scope } = args?.request as { scope: AiScope };
    const active = {
      source: { ...siblingOwner, story_id: doc.storyId },
      title: doc.title,
      document_id: doc.documentId,
      reason: 'active',
    };
    const other = {
      source: siblingOwner,
      title: sibling.title,
      document_id: sibling.documentId,
      reason: 'available',
    };
    const allowed =
      (scope.mode === 'project' ||
        scope.source_keys.some((key) => key.story_id === sibling.storyId)) &&
      !scope.excluded_sources.some((key) => key.story_id === sibling.storyId);
    return {
      ...(response as object),
      blockers: [],
      included: allowed ? [active, other] : [active],
      omitted: allowed ? [] : [other],
    };
  });
  const session = new AiOperationSession();
  const pending = askAssistantChat('project', {
    ...doc,
    loadedDocument: doc,
    loadedContextDocuments: open ? [sibling] : [],
    question: 'Evidence?',
    aiOperation: session.bind('tab', 'local'),
  }).catch((error) => error);
  await waitFor(() => expect(session.snapshot()?.preview).toBeDefined());
  const refresh = async (change: Partial<AiScope>) => {
    const current = session.snapshot()!;
    session.refresh(current.id, { ...current.scope, ...change });
    await waitFor(() => expect(session.snapshot()?.preview).toBeDefined());
  };
  return { session, pending, refresh };
}

/** Search eligibility and permission to send a whole source are separate decisions.
 * The displayed roster comes from the native approval, including any omitted owners. */
it('starts with excerpts and requires a fresh opt-in when changing the follow-up catalog', async () => {
  installBridge();
  const handler = bridge.getMockImplementation()!;
  bridge.mockImplementation(async (command, args) => {
    const preview = await handler(command, args);
    if (command !== 'prepare_ai_operation') return preview;
    const { scope } = args?.request as { scope: AiScope };
    return {
      ...(preview as object),
      catalog: scope.allow_followups
        ? [
            {
              story_id: 'book',
              document_id: 'archive',
              document_type: 'manuscript',
              title: 'Archive ledger',
              kind: 'chapter',
              status: 'draft',
              pinned: false,
            },
          ]
        : [],
      catalog_omitted: 3,
    };
  });
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} />);
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = askAssistantChat('project', {
      ...doc,
      question: 'What happened?',
      aiOperation: session.bind('tab', 'local'),
    }).catch((error) => error);
  });
  const label = 'Allow full-document follow-ups';
  expect(screen.queryByLabelText(label)).toBeNull();
  await act(async () => {
    fireEvent.change(screen.getByLabelText('Allowed context'), { target: { value: 'project' } });
  });
  expect(screen.getByLabelText(label)).not.toBeChecked();
  expect(screen.getByText(/Excerpts only for supporting sources/)).toBeVisible();
  expect(screen.queryByText(/Archive ledger/)).toBeNull();
  const before = session.snapshot()!.id;
  await act(async () => {
    fireEvent.click(screen.getByLabelText(label));
  });
  expect(session.snapshot()?.id).not.toBe(before);
  expect(session.snapshot()?.scope.allow_followups).toBe(true);
  expect(screen.getByText(/Archive ledger/)).toHaveTextContent('book/archive');
  expect(screen.getByText(/3 more outside the catalog limit/)).toBeVisible();
  await act(async () => {
    fireEvent.change(screen.getByLabelText('Allowed context'), { target: { value: 'story' } });
  });
  expect(screen.getByLabelText(label)).not.toBeChecked();
  expect(screen.queryByText(/Archive ledger/)).toBeNull();
  expect(bridge.mock.calls.some(([command]) => command === 'ask_assistant_chat')).toBe(false);
  await act(async () => {
    await session.cancel(session.snapshot()!.id);
    await pending;
  });
});

/** A hidden edit must neither revoke the active preview nor ride along in the next wire request. */
it('keeps an excluded same-ID chapter private and reads its latest blank overlay only after permission', async () => {
  const { session, pending, refresh } = await prepareSiblingReview();
  const first = session.snapshot();
  session.reconcile([targetTab, { ...siblingTab, content: 'private now' }, noteTab]);
  expect(session.snapshot()).toBe(first);
  expect(JSON.stringify(bridge.mock.calls)).not.toContain('private before');
  await refresh({ mode: 'project', excluded_sources: [siblingOwner, noteOwner] });
  const restricted = session.snapshot();
  session.reconcile([targetTab, { ...siblingTab, title: 'New title', content: '' }]);
  expect(session.snapshot()).toBe(restricted);
  expect(JSON.stringify(bridge.mock.calls)).not.toContain('private now');
  expect(JSON.stringify(bridge.mock.calls)).not.toContain('Hidden note');
  await refresh({ mode: 'selected', excluded_sources: [], source_keys: [siblingOwner] });
  const review = session.snapshot()!;
  await session.approve(review.id, 'direct');
  await pending;
  const sent = bridge.mock.calls.find(([name]) => name === 'ask_assistant_chat_with_progress');
  expect(sent?.[1]?.request).toMatchObject({
    loaded_context_documents: [
      { story_id: 'sibling', document_id: 'chapter', title: 'New title', content: '' },
    ],
  });
  expect(JSON.stringify(sent)).not.toContain('private');
});

/** Both directions matter: a new blank buffer must override an allowed saved chapter. */
it.each(['edit', 'rename', 'close', 'open'] as const)(
  'revokes approval when an allowed overlay changes by %s',
  async (change) => {
    const { session, pending, refresh } = await prepareSiblingReview(change !== 'open');
    await refresh({ mode: 'selected', source_keys: [siblingOwner] });
    const id = session.snapshot()!.id;
    const tabs =
      change === 'close'
        ? []
        : [
            change === 'rename'
              ? { ...siblingTab, title: 'Renamed' }
              : { ...siblingTab, content: '' },
          ];
    session.reconcile([targetTab, ...tabs]);
    expect(session.snapshot()).toBeNull();
    expect(await pending).toBeInstanceOf(AiPreviewCancelled);
    await session.approve(id, 'direct');
    expect(bridge.mock.calls.some(([name]) => name === 'ask_assistant_chat_with_progress')).toBe(
      false,
    );
  },
);

it('drops closed hidden overlays and distinguishes note permissions from a chapter and its facts', async () => {
  const { session, pending, refresh } = await prepareSiblingReview();
  session.reconcile([targetTab, noteTab]);
  await refresh({
    mode: 'selected',
    source_keys: [siblingOwner, { ...noteOwner, kind: 'world_fact' }],
  });
  const id = session.snapshot()!.id;
  await session.approve(id, 'direct');
  await pending;
  const sent = bridge.mock.calls.find(([name]) => name === 'ask_assistant_chat_with_progress');
  expect(sent?.[1]?.request).toMatchObject({ loaded_context_documents: [] });
});

/** Native listener registration is asynchronous. Consent still has to hold until invoke starts. */
it('rechecks newly opened permitted buffers between approval and dispatch', async () => {
  const { session, pending, refresh } = await prepareSiblingReview(false);
  await refresh({ mode: 'selected', source_keys: [siblingOwner] });
  const approved = session.approve(session.snapshot()!.id, 'direct');
  session.reconcile([targetTab, { ...siblingTab, content: '' }]);
  await approved;
  expect(await pending).toBeInstanceOf(Error);
  expect(bridge.mock.calls.some(([name]) => name === 'ask_assistant_chat_with_progress')).toBe(
    false,
  );
});

/** The original target is always part of the authorization even if no sibling is selected. */
it('revokes an active-only preview when the target becomes blank', async () => {
  const { session, pending } = await prepareSiblingReview();
  session.reconcile([{ ...targetTab, content: '' }, siblingTab]);
  expect(await pending).toBeInstanceOf(AiPreviewCancelled);
  expect(session.snapshot()).toBeNull();
});

/** Story scope includes newly opened chapters of this story only, never same-ID notes or other stories. */
it('projects only same-story buffers into a renewed story request', async () => {
  const { session, pending, refresh } = await prepareSiblingReview();
  session.reconcile([
    targetTab,
    siblingTab,
    noteTab,
    createOpenDocumentTab({ ...doc, documentId: 'opening', content: 'Same story.' }),
  ]);
  await refresh({ mode: 'story' });
  await session.approve(session.snapshot()!.id, 'direct');
  await pending;
  const sent = bridge.mock.calls.find(
    ([command]) => command === 'ask_assistant_chat_with_progress',
  );
  expect(sent?.[1]?.request).toMatchObject({
    loaded_context_documents: [
      { story_id: doc.storyId, document_id: 'opening', content: 'Same story.' },
    ],
  });
  expect(JSON.stringify(sent)).not.toMatch(/private before|Hidden note/);
});

/** A local ranking change renews the preview without authorizing a send. */
it('previews meaning matches separately and clears the option for active-only scope', async () => {
  installBridge();
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} />);
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = askAssistantChat('project', {
      ...doc,
      question: 'Check',
      aiOperation: session.bind('tab-a', 'local'),
    }).catch((e) => e);
  });
  const mode = (value: string) =>
    act(async () => {
      fireEvent.change(screen.getByLabelText('Allowed context'), { target: { value } });
    });
  const label = /Include matches by meaning/;
  expect(screen.queryByLabelText(label)).toBeNull();
  await mode('story');
  const previous = session.snapshot()!;
  await act(async () => {
    fireEvent.click(screen.getByLabelText(label));
  });
  expect(session.snapshot()?.scope).toMatchObject({
    semantic: true,
    mode: 'story',
    revision: previous.scope.revision + 1,
  });
  expect(session.snapshot()?.id).not.toBe(previous.id);
  await mode('active');
  expect(session.snapshot()?.scope.semantic).toBe(false);
  expect(
    bridge.mock.calls.every(([cmd]) =>
      ['prepare_ai_operation', 'manage_ai_capture', 'cancel_ai_operation'].includes(cmd),
    ),
  ).toBe(true);
  await act(async () => {
    fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
    await pending;
  });
});

/** The surrounding text comes from the native snapshot, including the choice to cross scenes. */
it('shows the exact selection excerpt and requires a new preview to expand it', async () => {
  installBridge();
  const handler = bridge.getMockImplementation()!;
  bridge.mockImplementation(async (command, args) => {
    const response = await handler(command, args);
    if (command !== 'prepare_ai_operation') return response;
    const { scope } = args?.request as { scope: AiScope };
    const expanded = scope.selection_context === 'nearby';
    const limited = scope.selection_context === 'selection';
    return {
      ...(response as object),
      evidence: [],
      blockers: [],
      selection: {
        selected: 'Needle',
        excerpt: limited
          ? '[selected text]'
          : '🌊 [selected text] starts here.' + (expanded ? '\r\n***\r\nLater secret.' : ''),
        before_bytes: limited ? 0 : 5,
        after_bytes: limited ? 0 : expanded ? 33 : 13,
        needs_choice: false,
      },
    };
  });
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} />);
  const binding = session.bind('tab-a', 'local', {
    policy: { mode: 'scene', cutoff: 5 },
    mixed: true,
    selectionInside: true,
    label: 'Scene 1',
  });
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = rewriteSelection('project', {
      ...doc,
      loadedDocument: { ...doc, content: '🌊 Needle starts here.\r\n***\r\nLater secret.' },
      selection: { start: 3, end: 9, text: 'Needle' },
      aiOperation: binding,
    }).catch((e) => e);
  });
  const first = session.snapshot()!;
  expect(first.scope.strict_scene).toBe(true);
  expect(first.scope.selection_context).toBe('selection');
  expect(screen.getByText(/Even the current scene/)).toBeVisible();
  expect(screen.queryByText(/starts here/)).toBeNull();
  await act(async () => {
    fireEvent.change(screen.getByLabelText('Surrounding text'), { target: { value: 'scene' } });
  });
  expect(screen.getByText('Needle')).toBeVisible();
  expect(screen.getByText(/5 bytes before/)).toBeVisible();
  expect(screen.getByText('🌊 [selected text] starts here.')).toBeVisible();
  expect(screen.queryByText(/Later secret/)).toBeNull();
  await act(async () => {
    fireEvent.change(screen.getByLabelText('Surrounding text'), { target: { value: 'nearby' } });
  });
  expect(session.snapshot()?.id).not.toBe(first.id);
  expect(screen.getByText(/Later secret/).textContent).toContain('\r\n***\r\nLater secret.');
  fireEvent.change(screen.getByLabelText('Scene year'), { target: { value: '4' } });
  await act(async () => {
    fireEvent.click(screen.getByRole('button', { name: 'Apply scene' }));
  });
  expect(session.snapshot()?.scope.selection_context).toBe('selection');
  expect(screen.queryByText(/Later secret/)).toBeNull();
  expect(bridge.mock.calls.some(([command]) => command === 'rewrite_selection')).toBe(false);
  await act(async () => {
    fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
    await pending;
  });
});

/** A whole-target exception belongs to the current scene decision only. */
it.each([
  ['Scene year', '4'],
  ['Order within year', '0'],
])('asks for full-target consent again when the cutoff changes via %s', async (label, value) => {
  installBridge();
  const handler = bridge.getMockImplementation()!;
  bridge.mockImplementation(async (command, args) => {
    const response = await handler(command, args);
    if (command !== 'prepare_ai_operation') return response;
    const { scope } = args?.request as { scope: AiScope };
    return {
      ...(response as object),
      active_text: 'An uncertain chapter.',
      target_warning: 'Missing scene dates',
      blockers: scope.allow_full_target ? [] : ['Review the current document.'],
    };
  });
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} />);
  const binding = session.bind('tab-a', 'local', {
    policy: { mode: 'scene', cutoff: 5 },
    mixed: false,
    label: 'Scene 1',
  });
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = askAssistantChat('project', {
      ...doc,
      question: 'Check',
      aiOperation: binding,
    }).catch((e) => e);
  });
  const approve = () => screen.getByRole('button', { name: 'Approve and send' });
  expect(approve()).toBeDisabled();
  await act(async () => {
    fireEvent.click(screen.getByLabelText(/Allow the full current document/));
  });
  expect(approve()).toBeEnabled();
  fireEvent.change(screen.getByLabelText(label), { target: { value } });
  await act(async () => {
    fireEvent.click(screen.getByRole('button', { name: 'Apply scene' }));
  });
  expect(approve()).toBeDisabled();
  expect(screen.getByLabelText(/Allow the full current document/)).not.toBeChecked();
  if (label === 'Order within year')
    expect(session.snapshot()?.scope.temporal).toMatchObject({ cutoff: 5, cutoff_order: 0 });
  await act(async () => {
    fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
    await pending;
  });
});

/** The new filter is per approval. Project-wide overlays disappear before IPC and
 * an earlier full-text exception cannot be carried into the renewed permission. */
it('renews the scene approval and withholds other drafts for confirmed knowledge only', async () => {
  installBridge();
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} viewpoints={[{ id: 'pov', name: 'Reader' }]} />);
  const binding = session.bind('tab-a', 'local', {
    policy: { mode: 'scene', cutoff: 5, viewpoint_id: 'pov' },
    mixed: false,
    label: 'Scene 1',
  });
  binding.writingGuides = { version: 'one', ids: ['voice'] };
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = askAssistantChat('project', {
      ...doc,
      loadedDocument: doc,
      loadedContextDocuments: [sibling],
      question: 'Check',
      aiOperation: binding,
    }).catch((e) => e);
  });
  const label = 'Confirmed viewpoint knowledge only';
  expect(screen.getByLabelText(label)).not.toBeChecked();
  await act(async () => {
    fireEvent.change(screen.getByLabelText('Allowed context'), { target: { value: 'project' } });
  });
  await act(async () => {
    const previous = session.snapshot()!;
    session.refresh(previous.id, { ...previous.scope, allow_full_target: true });
  });
  const first = session.snapshot()!;
  expect(first.scope.allow_full_target).toBe(true);
  await act(async () => {
    fireEvent.click(screen.getByLabelText(label));
  });
  const renewed = session.snapshot()!;
  expect(renewed.id).not.toBe(first.id);
  expect(renewed.scope).toMatchObject({
    strict_scene: true,
    confirmed_only: true,
    allow_full_target: false,
    mode: 'project',
  });
  expect(screen.getByLabelText('Strict scene filtering')).toBeDisabled();
  expect(screen.getByText(/Review your current text and instructions/)).toBeVisible();
  const prepared = bridge.mock.calls.filter(([command]) => command === 'prepare_ai_operation');
  expect(prepared[prepared.length - 2]?.[1]?.request).toMatchObject({
    input: { loaded_context_documents: [expect.objectContaining({ content: sibling.content })] },
  });
  expect(prepared[prepared.length - 1]?.[1]?.request).toMatchObject({
    scope: { confirmed_only: true, temporal: { viewpoint_id: 'pov' } },
    input: { loaded_context_documents: [] },
  });
  await act(async () => {
    fireEvent.click(screen.getByRole('button', { name: /Remove writing guides/ }));
  });
  expect(session.snapshot()?.scope.writing_guides).toBeUndefined();
  expect(session.snapshot()?.scope.confirmed_only).toBe(true);
  fireEvent.change(screen.getByLabelText('Evidence mode'), { target: { value: 'research' } });
  expect(screen.getByText(/Applying research mode turns off/)).toBeVisible();
  await act(async () => {
    fireEvent.click(screen.getByRole('button', { name: 'Apply research mode' }));
  });
  expect(session.snapshot()?.scope.confirmed_only).toBe(false);
  expect(screen.queryByLabelText(label)).toBeNull();
  expect(bridge.mock.calls.some(([command]) => command === 'ask_assistant_chat')).toBe(false);
  await act(async () => {
    fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
    await pending;
  });
});

/** Whole-chapter review must not silently apply a flashback cutoff to later scenes. */
it('explains mixed dates in preview and allows an explicit scene choice without dispatch', async () => {
  installBridge();
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} />);
  const binding = session.bind('tab-a', 'local', {
    policy: { mode: 'scene', cutoff: 1205, viewpoint_id: null },
    mixed: true,
    label: 'Scene 2',
  });
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = askAssistantChat('project', {
      ...doc,
      question: 'Check',
      aiOperation: binding,
    }).catch((e) => e);
  });
  expect(session.snapshot()?.scope.temporal.mode).toBe('research');
  expect(screen.getByText(/different or unknown dates/)).toBeVisible();
  await act(async () => {
    fireEvent.click(screen.getByRole('button', { name: /Use Scene 2/ }));
  });
  expect(session.snapshot()?.scope.temporal.cutoff).toBe(1205);
  await act(async () => {
    fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
    await pending;
  });
});

/** A scene shortcut must drop prose, notes and omitted facts without dropping a conflicting pin. */
it('narrows scene context to the current chapter and already included facts before approval', async () => {
  installBridge();
  const handler = bridge.getMockImplementation()!;
  const fact = { project_id: 'p', kind: 'world_fact', story_id: null, document_id: 'harbor' };
  const note = { ...fact, kind: 'world_entry' };
  const later = { ...fact, kind: 'manuscript', story_id: 'story', document_id: 'later' };
  const omitted = { ...fact, document_id: 'unavailable' };
  bridge.mockImplementation(async (command, args) => {
    const base = await handler(command, args);
    if (command !== 'prepare_ai_operation') return base;
    const { scope } = args?.request as { scope: AiScope };
    const included = scope.mode === 'selected' ? [fact] : [fact, note, later];
    return {
      ...(base as object),
      included: included.map((source) => ({
        source,
        document_id: source.document_id,
        title: source.kind,
        reason: 'available',
      })),
      omitted: [
        { source: omitted, document_id: 'unavailable', title: 'Other', reason: 'excluded' },
      ],
      blockers: scope.mode === 'selected' ? ['A required pin is outside the approved scope.'] : [],
    };
  });
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} />);
  const binding = session.bind('tab-a', 'local', {
    policy: { mode: 'scene', cutoff: 1205, viewpoint_id: 'sailor' },
    mixed: false,
    label: 'Scene 1',
  });
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = askAssistantChat('project', {
      ...doc,
      question: 'Check',
      aiOperation: binding,
    }).catch((e) => e);
  });
  const initial = session.snapshot()!;
  await act(async () => {
    session.refresh(initial.id, {
      ...initial.scope,
      mode: 'project',
      pinned_sources: [{ ...later, kind: 'manuscript' }],
      excluded_sources: [{ ...omitted, kind: 'world_fact' }],
    });
  });
  fireEvent.click(await screen.findByText('Keep current chapter and included facts only'));
  await screen.findByText('A required pin is outside the approved scope.');
  expect(session.snapshot()?.scope).toMatchObject({
    mode: 'selected',
    source_keys: [fact],
    document_ids: [],
    pinned_sources: [later],
    excluded_sources: [omitted],
    temporal: binding.scene!.policy,
  });
  expect(screen.getByRole('button', { name: 'Approve and send' })).toBeDisabled();
  expect(bridge.mock.calls.some(([cmd]) => cmd === 'ask_assistant_chat_with_progress')).toBe(false);
  await act(async () => {
    session.dispose();
    await pending;
  });
});

/** All omitted choices stay reachable, including after the source moves on re-preview. */
it('pages a large catalog and restores the selected control', async () => {
  installBridge();
  const handler = bridge.getMockImplementation()!;
  const entries = Array.from({ length: 1000 }, (_, i) => ({
    source: { project_id: 'p', kind: 'manuscript', story_id: 'book', document_id: String(i) },
    document_id: String(i),
    title: 'Source ' + i,
    reason: 'outside scope',
  }));
  bridge.mockImplementation(async (command, args) => {
    const base = await handler(command, args);
    if (command !== 'prepare_ai_operation') return base;
    const req = args?.request as { scope: AiScope };
    const picked = req.scope.source_keys.length > 0;
    return {
      ...(base as object),
      blockers: [],
      included: picked ? [entries[999]] : [],
      omitted: picked ? entries.slice(0, 999) : entries,
    };
  });
  const session = new AiOperationSession();
  const { container } = render(<AiOperationReview session={session} />);
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = askAssistantChat('project', {
      ...doc,
      question: 'Where?',
      aiOperation: session.bind('tab', 'local'),
    }).catch((e) => e);
  });
  fireEvent.change(screen.getByLabelText('Allowed context'), { target: { value: 'selected' } });
  await screen.findByText('Additional sources');
  expect(container.querySelectorAll('.story-memory-source').length).toBeLessThanOrEqual(40);
  expect(container.querySelectorAll('.context-selection-item').length).toBeLessThanOrEqual(40);
  fireEvent.change(screen.getByLabelText('Filter additional sources'), {
    target: { value: 'Source 999' },
  });
  fireEvent.click(screen.getByLabelText('Include book · Source 999'));
  await waitFor(() => expect(screen.getByLabelText('Include book · Source 999')).toHaveFocus());
  expect(screen.getByLabelText('Include book · Source 999')).toBeChecked();
  await act(async () => {
    await session.cancel(session.snapshot()!.id);
    await pending;
  });
});

/** The native result stays pending while hundreds of provisional events arrive between frames. */
it('coalesces ordered deltas and revokes a queued frame on Stop', async () => {
  installBridge();
  const handler = bridge.getMockImplementation()!;
  let release!: () => void;
  const gate = new Promise<void>((resolve) => {
    release = resolve;
  });
  bridge.mockImplementation(async (command, args) => {
    if (command === 'ask_assistant_chat_with_progress') await gate;
    return handler(command, args);
  });
  let deliver!: (event: { payload: unknown }) => void;
  vi.doMock('@tauri-apps/api/event', () => ({
    listen: async (_: string, fn: typeof deliver) => {
      deliver = fn;
      return () => {};
    },
  }));
  vi.stubGlobal('__TAURI_INTERNALS__', {});
  const session = new AiOperationSession();
  try {
    const pending = askAssistantChat('project', {
      ...doc,
      question: 'Where?',
      aiOperation: session.bind('tab', 'local'),
    }).catch((e) => e);
    await waitFor(() => expect(session.snapshot()?.preview).toBeDefined());
    const review = session.snapshot()!;
    session.refresh(review.id, { ...review.scope, mode: 'project' });
    await waitFor(() => expect(session.snapshot()?.preview?.blockers).toEqual([]));
    const renewed = session.snapshot()!.id;
    const approved = session.approve(renewed, 'direct');
    await waitFor(() => expect(deliver).toBeDefined());
    const notify = vi.fn();
    session.subscribe(notify);
    let frame!: (time: number) => void;
    vi.stubGlobal('requestAnimationFrame', (fn: (time: number) => void) => {
      frame = fn;
      return 1;
    });
    vi.stubGlobal('cancelAnimationFrame', vi.fn());
    const send = (sequence: number) =>
      deliver({
        payload: {
          operation_id: renewed,
          session_id: session.id,
          target_id: 'chapter',
          sequence,
          kind: 'delta',
          phase: 'Writing',
          payload: { text: String(sequence) },
        },
      });
    for (let i = 1; i <= 200; i++) send(i);
    send(199);
    expect(notify.mock.calls.length).toBeLessThanOrEqual(1);
    frame(1);
    expect(session.progressSnapshot().get('tab')?.text).toBe(
      Array.from({ length: 200 }, (_, i) => i + 1).join(''),
    );
    send(201);
    await session.stop('tab');
    frame(2);
    send(202);
    release();
    await approved;
    expect(session.progressSnapshot().size).toBe(0);
    expect(await pending).toBeInstanceOf(Error);
  } finally {
    release();
    session.dispose();
    vi.unstubAllGlobals();
    vi.doUnmock('@tauri-apps/api/event');
  }
});

/** Switching routes must replace the first call estimate and the target count together. */
it('shows the continuity route and instruction cost before releasing the request', async () => {
  installBridge();
  const handler = bridge.getMockImplementation()!;
  bridge.mockImplementation(async (command, args) => {
    const result = await handler(command, args);
    if (command !== 'prepare_ai_operation') return result;
    const prepared = result as { execution: Record<string, unknown> };
    const common = {
      estimated: true,
      margin: 205,
      shortfall: 0,
      output_tokens: 1024,
      preferred_output: 1024,
      minimum_output: 512,
      instruction_tokens: 1100,
    };
    return {
      ...prepared,
      execution: { ...prepared.execution, route: 'automatic' },
      routes: ['automatic', 'direct'],
      blockers: [],
      budget: { ...common, phase: 'continuity_section', section_count: 2, input_tokens: 1412 },
      direct_budget: { ...common, phase: 'continuity', input_tokens: 2781 },
    };
  });
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} />);
  let pending!: Promise<unknown>;
  await act(async () => {
    pending = runContinuityAudit('project', {
      storyId: 'story',
      documentId: 'chapter',
      loadedDocument: doc,
      aiOperation: session.bind('tab', 'local'),
    });
  });
  expect(screen.getByText('First request · Continuity section')).toBeVisible();
  expect(screen.getByText(/Section 1 of 2 planned/)).toBeVisible();
  expect(screen.getByText(/Estimated input 1412/)).toBeVisible();
  expect(screen.getByText(/system instructions \(1100 tokens\)/)).toBeVisible();
  fireEvent.change(screen.getByLabelText('Processing route'), { target: { value: 'direct' } });
  expect(screen.getByText('First request · Continuity audit')).toBeVisible();
  expect(screen.queryByText(/Section 1 of/)).toBeNull();
  expect(screen.getByText(/Estimated input 2781/)).toBeVisible();
  expect(bridge.mock.calls.some(([command]) => command === 'run_continuity_audit')).toBe(false);
  await act(async () => {
    fireEvent.click(screen.getByRole('button', { name: 'Approve and send' }));
    await pending;
  });
  expect(
    bridge.mock.calls.find(([name]) => name === 'run_continuity_audit')?.[1]?.execution,
  ).toMatchObject({ route: 'direct' });
});
