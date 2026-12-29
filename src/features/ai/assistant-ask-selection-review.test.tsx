/** Check the real Ask session and review dialog with an isolated, non-networked Tauri bridge. */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { invokeCommand } from '../../shared/api/tauriClient';
import { createOpenDocumentTab } from '../editor/multiple-document-tabs.store';
import { AiOperationSession, AiPreviewCancelled } from './ai-operation';
import { askAssistantChat } from './assistant-chat.api';
import {
  askSelectionCurrent,
  askSelectionHighlight,
  captureAskSelection,
} from './assistant-ask-selection';
import { AiOperationReview } from './context-selection-transparency';

vi.mock('../../shared/api/tauriClient', () => ({ invokeCommand: vi.fn() }));
const bridge = vi.mocked(invokeCommand);
const source = 'Bell rang.\r\n***\r\n🔔 Bell rang. She turned.\r\n***\r\nThe seal is violet.';
const range = {
  start: source.lastIndexOf('Bell'),
  end: source.lastIndexOf('Bell') + 10,
  text: 'Bell rang.',
};
const draft = {
  storyId: 'story',
  documentId: 'chapter',
  title: 'Bell',
  content: source,
  wordCount: 10,
  sceneCount: 3,
};
const tab = { ...createOpenDocumentTab(draft), generation: 7 };
const attachment = captureAskSelection('project', tab, range)!;

/** The native projector has separate coverage. Here the bridge echoes its selected scope. */
beforeEach(() => {
  bridge.mockReset().mockImplementation(async (command, args) => {
    if (command === 'manage_ai_capture') return { enabled: false };
    if (command !== 'prepare_ai_operation') return {};
    const request = args?.request as {
      operation_id: string;
      scope: { revision: number };
      input: { selection_attachment: { scope: string } };
    };
    const mode = request.input.selection_attachment.scope;
    return {
      execution: {
        operation_id: request.operation_id,
        scope_revision: request.scope.revision,
        profile_id: 'model',
        route: 'direct',
      },
      expires_in_ms: 300000,
      model: 'Test',
      context_limit: 4096,
      settings: {},
      selection: {
        selected: range.text,
        excerpt:
          mode === 'chapter' ? source : mode === 'scene' ? '🔔 Bell rang. She turned.' : range.text,
      },
      included: [],
      omitted: [],
      routes: ['direct'],
      blockers: [],
      budget: { estimated: true, input_tokens: 20, output_tokens: 20, margin: 2, shortfall: 0 },
    };
  });
});

/** Include broad prior state to ensure an attachment cannot accidentally inherit it. */
function ask(session: AiOperationSession) {
  return askAssistantChat('project', {
    storyId: draft.storyId,
    documentId: draft.documentId,
    question: 'Is it ominous?',
    loadedDocument: draft,
    selectionAttachment: attachment,
    conversationTurns: [{ role: 'user', text: 'unrelated chat' }],
    loadedContextDocuments: [{ ...draft, documentId: 'hidden', content: 'unrelated notes' }],
    aiOperation: session.bind('owner', 'model'),
  });
}

it('keeps raw offsets across CRLF and emoji, and rejects replacement, reload and split boundaries', () => {
  expect(attachment).toMatchObject({ ...range, generation: 7, scope: 'selection' });
  const display = askSelectionHighlight(attachment, source);
  expect(source.replace(/\r\n/g, '\n').slice(display.start, display.end)).toBe(range.text);
  expect(askSelectionCurrent(attachment, 'project', tab)).toBe(true);
  expect(askSelectionCurrent(attachment, 'copy', tab)).toBe(false);
  expect(askSelectionCurrent(attachment, 'project', { ...tab, generation: 8 })).toBe(false);
  expect(askSelectionCurrent(attachment, 'project', { ...tab, content: 'Bell rang.' })).toBe(false);
  expect(askSelectionCurrent(attachment, 'project', { ...tab, reloadEpoch: 1 })).toBe(false);
  expect(askSelectionCurrent(attachment, 'project', { ...tab, undoLifetime: -1 })).toBe(false);
  for (const start of [source.indexOf('🔔') + 1, source.indexOf('\r') + 1]) {
    expect(
      captureAskSelection('project', tab, {
        start,
        end: range.end,
        text: source.slice(start, range.end),
      }),
    ).toBeNull();
  }
});

it('keeps the question separate and renews approval before scene or chapter expansion', async () => {
  const session = new AiOperationSession();
  render(<AiOperationReview session={session} />);
  let pending!: ReturnType<typeof ask>;
  await act(async () => {
    pending = ask(session);
  });
  expect(await screen.findByText('Is it ominous?')).toBeVisible();
  expect(screen.getByLabelText('Passage context')).toHaveValue('selection');
  expect(screen.queryByLabelText('Allowed context')).toBeNull();
  expect(screen.queryByText(/She turned/)).toBeNull();
  fireEvent.change(screen.getByLabelText('Passage context'), { target: { value: 'scene' } });
  expect(await screen.findByText(/She turned/)).toBeVisible();
  expect(screen.queryByText(/violet/)).toBeNull();
  fireEvent.change(screen.getByLabelText('Passage context'), { target: { value: 'chapter' } });
  expect(await screen.findByText(/violet/)).toBeVisible();
  const requests = bridge.mock.calls
    .filter(([cmd]) => cmd === 'prepare_ai_operation')
    .map(([, args]) => args?.request);
  expect(requests).toHaveLength(3);
  for (const [index, scope] of ['selection', 'scene', 'chapter'].entries()) {
    expect(requests[index]).toMatchObject({
      scope: { mode: 'active', revision: index + 1 },
      input: {
        question: 'Is it ominous?',
        conversation_turns: [],
        loaded_context_documents: [],
        selection_attachment: {
          project_id: 'project',
          story_id: 'story',
          document_id: 'chapter',
          generation: 7,
          ...range,
          scope,
        },
      },
    });
  }
  expect(bridge.mock.calls.some(([cmd]) => cmd.startsWith('ask_assistant'))).toBe(false);
  await act(async () => {
    fireEvent.click(screen.getByRole('button', { name: 'Approve and send' }));
    await pending;
  });
  expect(bridge.mock.calls.filter(([cmd]) => cmd.startsWith('ask_assistant'))).toHaveLength(1);
});

it.each(['generation', 'switch', 'delete'])(
  'revokes a preview on %s without authorizing stale advice',
  async (change) => {
    const session = new AiOperationSession();
    const pending = ask(session);
    const rejected = expect(pending).rejects.toBeInstanceOf(AiPreviewCancelled);
    await waitFor(() => expect(session.snapshot()?.preview).toBeTruthy());
    const current = change === 'generation' ? { ...tab, generation: 8 } : tab;
    session.reconcile(
      change === 'delete' ? [] : [current],
      change === 'switch' ? 'different' : tab.id,
    );
    await rejected;
    expect(session.snapshot()).toBeNull();
    expect(bridge.mock.calls.some(([cmd]) => cmd.startsWith('ask_assistant'))).toBe(false);
  },
);

it('withholds approval if a bridge drops the attachment or expands a selection-only preview', async () => {
  const prepare = bridge.getMockImplementation()!;
  for (const selection of [null, { selected: range.text, excerpt: source }]) {
    const session = new AiOperationSession();
    bridge.mockImplementationOnce(async (command, args) => ({
      ...((await prepare(command, args)) as object),
      selection,
    }));
    const failed = expect(ask(session)).rejects.toBeInstanceOf(AiPreviewCancelled);
    await waitFor(() => expect(session.snapshot()?.error).toBeTruthy());
    const id = session.snapshot()!.id;
    await session.approve(id, 'direct');
    expect(bridge.mock.calls.some(([cmd]) => cmd.startsWith('ask_assistant'))).toBe(false);
    await session.cancel(id);
    await failed;
  }
});
