/** Exercises local approval, expiry and disclosure with an isolated Tauri bridge. */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';

import { invokeCommand } from '../../shared/api/tauriClient';
import { AiOperationSession } from './ai-operation';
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
      settings: { temperature: 0.3, sampling_mode: 'editing' },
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
