/** Exercise real session admission against a controllable offline webview bridge. */
import { fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { createOpenDocumentTab } from '../editor/multiple-document-tabs.store';
import {
  acceptAiEvent,
  AiOperationSession,
  AiOperationStopped,
  AiPreviewCancelled,
  type AiProgress,
} from './ai-operation';
import { OperationControls } from './operation-controls';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));

afterEach(() => {
  vi.mocked(invokeCommand).mockReset();
  vi.useRealTimers();
});

/** Identical chapter IDs may exist in several stories. Only the qualified tab can own a task. */
function tab(storyId: string) {
  return createOpenDocumentTab({
    storyId,
    documentId: 'chapter',
    title: 'Book ' + storyId,
    content: 'Text',
  });
}

/** No live service is needed. A dispatched request waits until the test releases it. */
function bridge(rejectedStory?: string) {
  const session = new AiOperationSession();
  const sent: string[] = [];
  const complete = new Map<string, () => void>();
  vi.mocked(invokeCommand).mockImplementation(async (command, args) => {
    if (command === 'cancel_ai_operation') return 'cancelled';
    if (command === 'prepare_ai_operation') {
      const request = args?.request as {
        operation_id: string;
        profile_id: string;
        scope: { revision: number };
      };
      return {
        execution: {
          operation_id: request.operation_id,
          profile_id: request.profile_id,
          scope_revision: request.scope.revision,
          route: 'direct',
        },
        destination: request.profile_id,
        budget: { input_tokens: 60, output_tokens: 80, margin: 4, shortfall: 0, estimated: true },
        expires_in_ms: 60_000,
        blockers: [],
        routes: ['direct'],
        included: [],
      };
    }
    const owner = (args?.request as { story_id: string }).story_id;
    sent.push(owner);
    await new Promise<void>((resolve) => complete.set(owner, resolve));
    if (owner === rejectedStory) throw new Error('preview_expired');
    return owner;
  });

  const approve = async (
    story: string,
    destination = 'http://localhost:8080/v1',
    stillCurrent?: () => boolean,
  ) => {
    const doc = tab(story);
    const input = {
      story_id: story,
      document_id: 'chapter',
      project_path: 'book',
      loaded_document: {
        story_id: story,
        document_id: 'chapter',
        title: doc.title,
        content: doc.content,
        word_count: 1,
        scene_count: 1,
      },
    };
    const result = session
      .request({ ...session.bind(story, destination), stillCurrent }, 'chat', 'ask', input)
      .catch((error: unknown) => error);
    await Promise.resolve();
    const review = session.snapshot()!;
    expect(review.preview).toBeDefined();
    const dispatch = session.approve(review.id, 'direct');
    await Promise.resolve();
    return { result, dispatch };
  };
  return { session, sent, complete, approve };
}

it('queues aliases in order, skips a cancelled waiter, and releases other servers immediately', async () => {
  const { session, sent, complete, approve } = bridge();
  const first = await approve('A');
  const cancelled = await approve('B', 'http://127.0.0.1:8080/other');
  const next = await approve('C', 'http://[::1]:8080/v1');
  const other = await approve('D', 'http://localhost:9090/v1');
  expect(sent).toEqual(['A', 'D']);
  expect(session.progressSnapshot().get('B')?.waiting).toBe(true);
  await session.stop('B');
  expect(await cancelled.result).toBeInstanceOf(AiPreviewCancelled);
  await cancelled.dispatch;
  complete.get('D')!();
  await other.dispatch;
  expect(sent).toEqual(['A', 'D']);
  complete.get('A')!();
  await first.dispatch;
  await Promise.resolve();
  expect(sent).toEqual(['A', 'D', 'C']);
  complete.get('C')!();
  await next.dispatch;
  expect(session.progressSnapshot().size).toBe(0);
});

it('releases in order after native rejection without opening a stale approval over another tab', async () => {
  const { session, sent, complete, approve } = bridge('B');
  const first = await approve('A');
  const second = await approve('B');
  const third = await approve('C');
  expect(sent).toEqual(['A']);
  complete.get('A')!();
  await first.dispatch;
  await Promise.resolve();
  expect(sent).toEqual(['A', 'B']);
  complete.get('B')!();
  await second.dispatch;
  expect(String(await second.result)).toMatch(/review this request again/i);
  expect(session.snapshot()).toBeNull();
  expect(sent).toEqual(['A', 'B', 'C']);
  complete.get('C')!();
  await third.dispatch;
});

it('waits for native settlement after Stop and rechecks the queued writing target', async () => {
  const { session, sent, complete, approve } = bridge();
  let current = true;
  const first = await approve('A');
  const second = await approve('B', undefined, () => current);
  await session.stop('A');
  expect(await first.result).toBeInstanceOf(AiOperationStopped);
  expect(sent).toEqual(['A']);
  current = false;
  complete.get('A')!();
  await Promise.all([first.dispatch, second.dispatch]);
  expect(String(await second.result)).toMatch(/target changed/);
  expect(sent).toEqual(['A']);
});

it.each(['edit', 'close', 'dispose'])(
  'withdraws queued approval on %s without dispatch',
  async (action) => {
    const { session, sent, complete, approve } = bridge();
    const first = await approve('A');
    const second = await approve('B');
    if (action === 'dispose') session.dispose();
    else
      session.reconcile(
        action === 'close' ? [tab('A')] : [tab('A'), { ...tab('B'), content: 'Changed' }],
      );
    expect(await second.result).toBeInstanceOf(AiPreviewCancelled);
    complete.get('A')!();
    await Promise.all([first.dispatch, second.dispatch]);
    expect(sent).toEqual(['A']);
  },
);

it.each(['reopen', 'reload', 'generation'])('revokes a same-text target on %s', async (change) => {
  const { session, sent, complete, approve } = bridge();
  const a = tab('A');
  const b = tab('B');
  session.reconcile([a, b]);
  const first = await approve('A');
  const second = await approve('B');
  const next =
    change === 'reopen'
      ? tab('B')
      : {
          ...b,
          ...(change === 'reload' ? { reloadEpoch: 1 } : { generation: 1 }),
        };
  session.reconcile([a, next]);
  expect(await second.result).toBeInstanceOf(AiPreviewCancelled);
  expect(session.interpretationSnapshot().has('B')).toBe(false);
  complete.get('A')!();
  await Promise.all([first.dispatch, second.dispatch]);
  expect(sent).toEqual(['A']);
});

it('expires while waiting and never refreshes or sends automatically', async () => {
  vi.useFakeTimers();
  const { session, sent, complete, approve } = bridge();
  const first = await approve('A');
  const second = await approve('B');
  await vi.advanceTimersByTimeAsync(60_001);
  expect(String(await second.result)).toMatch(/expired while waiting/);
  expect(session.snapshot()).toBeNull();
  expect(session.progressSnapshot().has('B')).toBe(false);
  complete.get('A')!();
  await Promise.all([first.dispatch, second.dispatch]);
  expect(sent).toEqual(['A']);
});

it('keeps a stable step label, splits attempts and ignores stale events with higher sequences', () => {
  const initial: AiProgress = {
    operationId: 'op',
    sessionId: 'window',
    targetId: 'chapter',
    sequence: 1,
    workflow: 'chat',
    phase: 'Starting',
    text: 'Invalid attempt',
    warning: '',
    terminal: null,
    attempt: 1,
  };
  const identity = { operation_id: 'op', session_id: 'window', target_id: 'chapter' };
  const planning = acceptAiEvent(initial, {
    ...identity,
    sequence: 2,
    kind: 'progress',
    phase: 'rewrite',
    payload: { progress: { label: 'Section two', status: 'running' }, attempt_ordinal: 1 },
  });
  expect(planning.text).toBe('');
  const next = acceptAiEvent(planning, {
    ...identity,
    sequence: 3,
    kind: 'delta',
    phase: 'receive',
    payload: { text: 'New', attempt_ordinal: 2 },
  });
  expect(next).toMatchObject({ text: 'New', phase: 'Section two', attempt: 2 });
  expect(
    acceptAiEvent(next, {
      ...identity,
      sequence: 4,
      kind: 'delta',
      phase: 'receive',
      payload: { text: 'Stale', attempt_ordinal: 1 },
    }),
  ).toBe(next);
  const repaired = acceptAiEvent(next, {
    ...identity,
    sequence: 5,
    kind: 'delta',
    phase: 'receive',
    payload: { text: 'Repair', attempt_ordinal: 3 },
  });
  expect(repaired.text).toBe('Repair');
  const large = acceptAiEvent(repaired, {
    ...identity,
    sequence: 6,
    kind: 'delta',
    phase: 'receive',
    payload: { text: 'A'.repeat(40000), attempt_ordinal: 3 },
  });
  expect(large.text.length).toBe(32768);
});

it('shows only background owners and returns to the exact story even for reused chapter IDs', async () => {
  const { session, complete, approve } = bridge();
  const first = await approve('A');
  const second = await approve('B');
  const onReturn = vi.fn();
  const onStop = vi.fn();
  const tabs = [tab('A'), tab('B')];
  render(
    <OperationControls
      progress={session.progressSnapshot()}
      visibleConversation="A"
      tabs={tabs}
      onReturn={onReturn}
      onStop={onStop}
    />,
  );
  expect(screen.queryByText('Book A')).toBeNull();
  expect(screen.getByText(/Waiting for model server/)).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Return to Book B' }));
  expect(onReturn).toHaveBeenCalledWith(tabs[1].id, 'chat');
  fireEvent.click(screen.getByRole('button', { name: 'Stop Book B' }));
  expect(onStop).toHaveBeenCalledWith('B', session.progressSnapshot().get('B')?.operationId);
  session.dispose();
  complete.get('A')!();
  await Promise.all([first.dispatch, second.dispatch]);
});
