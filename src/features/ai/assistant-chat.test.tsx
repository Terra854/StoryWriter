/**
 * Tests Assistant chat behavior for the ai feature. The cases describe the expected contract
 * for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Assistant Chat.
 */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';

import { AssistantChatView } from './assistant-chat';
import { acceptAiEvent, AiPreviewCancelled } from './ai-operation';
import {
  assistantMessagesWithUser,
  assistantMessagesWithAssistant,
  assistantMessagesWithError,
  assistantConversationKey,
  assistantConversationTurnsForRequest,
  assistantChatCanAsk,
  assistantErrorMessage,
  buildAssistantAutomaticContextCandidates,
  buildAssistantChatInput,
  mergeAssistantContextCandidates,
} from './assistant-chat.store';
import type { AssistantChatProgressEvent, AssistantChatResponse } from './assistant-chat.types';

/**
 * Stores the assistant Progress Listeners value used by the Assistant chat workflow.
 */
const assistantProgressListeners = vi.hoisted(
  () => [] as Array<(event: AssistantChatProgressEvent) => void>,
);

vi.mock('./assistant-chat.api', () => ({
  askAssistantChat: vi.fn(),
  listenForAssistantChatProgress: vi.fn(
    async (handler: (event: AssistantChatProgressEvent) => void) => {
      assistantProgressListeners.push(handler);
      return () => {
        const index = assistantProgressListeners.indexOf(handler);
        if (index >= 0) assistantProgressListeners.splice(index, 1);
      };
    },
  ),
}));

beforeEach(() => {
  assistantProgressListeners.length = 0;
});

/**
 * Stores the document value used by the Assistant chat workflow.
 */
const document = {
  story_id: 'story-main',
  document_id: 'chapter-1',
  title: 'Chapter 1',
  content: 'Lyra reached the Citadel.',
  word_count: 4,
  scene_count: 1,
  last_saved_at: null,
};

/**
 * Stores the entries value used by the Assistant chat workflow.
 */
const entries = [
  {
    id: 'entry_lyra',
    project_id: 'project-1',
    category_id: 'cat_character',
    name: 'Lyra',
    aliases: [],
    status: 'draft',
    summary: 'Bell listener.',
    notes_path: 'world/entries/entry_lyra.md',
    pinned: true,
  },
  {
    id: 'entry_citadel',
    project_id: 'project-1',
    category_id: 'cat_location',
    name: 'Citadel',
    aliases: [],
    status: 'canon',
    summary: 'Broken spires.',
    notes_path: 'world/entries/entry_citadel.md',
    pinned: false,
  },
];

/**
 * Stores the model Profiles value used by the Assistant chat workflow.
 */
const modelProfiles = [
  {
    id: 'profile-local',
    name: 'Local',
    model_service_address: 'http://localhost:1234/v1',
    model_name: 'local-model',
    request_mode: 'chat',
    context_limit: 32768,
    api_key: null,
    temperature_defaults: { drafting: 0.8, editing: 0.45, analysis: 0.2 },
    structured_output_reliability: 'high',
    long_form_suitability: 'good',
    capability_notes: [],
    capability_warnings: [],
    compatibility_status: 'passed',
    created_at: '2026-05-17T00:00:00Z',
    updated_at: '2026-05-17T00:00:00Z',
    last_tested_at: '2026-05-17T00:00:00Z',
  },
  {
    id: 'profile-hosted',
    name: 'Hosted',
    model_service_address: 'https://api.example.test/v1',
    model_name: 'hosted-model',
    request_mode: 'chat',
    context_limit: 131072,
    api_key: null,
    temperature_defaults: { drafting: 0.75, editing: 0.35, analysis: 0.1 },
    structured_output_reliability: 'high',
    long_form_suitability: 'good',
    capability_notes: [],
    capability_warnings: [],
    compatibility_status: 'passed',
    created_at: '2026-05-17T00:00:00Z',
    updated_at: '2026-05-17T00:00:00Z',
    last_tested_at: '2026-05-17T00:00:00Z',
  },
];

/**
 * Stores the response value used by the Assistant chat workflow.
 */
const response: AssistantChatResponse = {
  conversation: {
    id: 'conversation_chapter-1',
    project_id: 'project-1',
    active_document_id: 'chapter-1',
    messages: [],
  },
  assistant_message: {
    id: 'assistant_chapter-1',
    role: 'assistant',
    text: 'Focus the answer on Lyra.',
    created_at: '2026-05-17T00:00:00Z',
  },
  parsed_response: {
    workflow: 'assistant_chat',
    status: 'success',
    user_visible_text: 'Focus the answer on Lyra.',
    proposed_actions: [],
    metadata: { summary: 'Answered question' },
    warnings: [],
    errors: [],
  },
  prepared_request: {
    workflow: 'assistant_chat',
    instruction_template_id: 'assistant-chat-v1',
    active_document: {
      story_id: 'story-main',
      document_id: 'chapter-1',
      title: 'Chapter 1',
      excerpt: 'Lyra reached the Citadel.',
      word_count: 4,
      scene_count: 1,
    },
    context_plan: {
      id: 'context_plan_chapter-1_assistant_chat',
      workflow: 'assistant_chat',
      included: [
        {
          item_type: 'world_entry',
          id: 'entry_lyra',
          title: 'Lyra',
          content: 'Bell listener.',
          reason: 'Pinned by user',
          priority: 0,
        },
      ],
      excluded: [],
      truncated: [],
      estimated_input_tokens: 10,
      limit: 32768,
    },
    context_candidates: [],
    messages: [],
  },
  retrieval_steps: [
    {
      pass_number: 1,
      requested_documents: [
        {
          story_id: 'world-entry',
          document_id: 'entry_citadel',
          title: 'Citadel',
          document_type: 'world_entry',
          reason: 'Question asks about the Citadel.',
          resolution: 'added',
        },
      ],
      continued: true,
    },
  ],
  workspace: {
    project_id: 'project-1',
    project_name: 'Project',
    root_path: '/tmp/project',
    active_story_id: 'story-main',
    active_document_id: 'chapter-1',
    active_tab_id: null,
    open_tabs: [],
    tabs_initialized: false,
    stories: [],
    documents: [],
    world_entries: [],
  },
};

/**
 * Covers the behavior where the app builds assistant chat input from the active document.
 */
it('builds assistant chat input from the active document', () => {
  expect(buildAssistantChatInput(document, 'What should I revise?')).toEqual({
    storyId: 'story-main',
    documentId: 'chapter-1',
    question: 'What should I revise?',
    samplingMode: 'drafting',
    loadedDocument: {
      storyId: 'story-main',
      documentId: 'chapter-1',
      title: 'Chapter 1',
      content: 'Lyra reached the Citadel.',
      wordCount: 4,
      sceneCount: 1,
    },
  });
  expect(assistantChatCanAsk(document, 'What next?')).toBe(true);
  expect(assistantChatCanAsk({ ...document, story_id: 'world-entry' }, 'What next?')).toBe(true);
});

/**
 * Covers the behavior where the app keeps pinned context guaranteed and adds automatic manuscript mentions.
 */
it('keeps pinned context guaranteed and adds automatic manuscript mentions', () => {
  const automatic = buildAssistantAutomaticContextCandidates(
    'Lyra reached the Citadel.',
    'What matters about the Citadel?',
    entries,
  );
  const merged = mergeAssistantContextCandidates(entries, automatic);

  expect(merged.map((candidate) => [candidate.id, candidate.source, candidate.inclusion])).toEqual([
    ['entry_lyra', 'pinned', 'guaranteed'],
    ['entry_citadel', 'automatic', 'selected'],
  ]);
});

/**
 * Covers the behavior where the app builds a bounded conversation turn payload for follow-up asks.
 */
it('builds a bounded conversation turn payload for follow-up asks', () => {
  const messages = Array.from({ length: 14 }, (_, index) => ({
    id: `old-${index}`,
    role: 'user',
    text: `old turn ${index}`,
    created_at: '2026-05-17T00:00:00Z',
  })).concat([
    {
      id: 'question-yuzuki',
      role: 'user',
      text: 'Who is Yuzuki?',
      created_at: '2026-05-17T00:00:00Z',
    },
    {
      id: 'answer-yuzuki',
      role: 'assistant',
      text: 'Yuzuki is Yuzuki Akiyama.',
      created_at: '2026-05-17T00:00:00Z',
    },
  ]);
  messages.push(assistantErrorMessage('Transient endpoint failure'));

  expect(assistantConversationTurnsForRequest(messages)).toEqual(
    expect.arrayContaining([
      { role: 'user', text: 'Who is Yuzuki?' },
      { role: 'assistant', text: 'Yuzuki is Yuzuki Akiyama.' },
    ]),
  );
  expect(assistantConversationTurnsForRequest(messages)).toHaveLength(12);
  expect(assistantConversationTurnsForRequest(messages).map((turn) => turn.text)).not.toContain(
    'old turn 0',
  );
  expect(
    assistantConversationTurnsForRequest(messages).some((turn) =>
      turn.text.includes('Transient endpoint failure'),
    ),
  ).toBe(false);
  expect(assistantConversationKey('/tmp/project', document)).toBe(
    '/tmp/project::story-main::chapter-1',
  );
});

/**
 * Covers the behavior where the app submits questions from the assistant view.
 */
it('submits questions from the assistant view', async () => {
  const scrollTo = vi.fn();
  Object.defineProperty(HTMLElement.prototype, 'scrollTo', {
    configurable: true,
    value: scrollTo,
  });
  let resolveFirstAsk: (value: AssistantChatResponse) => void = () => {};
  let resolveSecondAsk: (value: AssistantChatResponse) => void = () => {};
  const secondResponse = {
    ...response,
    assistant_message: {
      ...response.assistant_message,
      id: 'assistant_chapter-1_follow-up',
      text: 'Use the previous Yuzuki answer.',
    },
  };
  const onAsk = vi
    .fn()
    .mockReturnValueOnce(
      new Promise<AssistantChatResponse>((resolve) => {
        resolveFirstAsk = resolve;
      }),
    )
    .mockReturnValueOnce(
      new Promise<AssistantChatResponse>((resolve) => {
        resolveSecondAsk = resolve;
      }),
    );

  render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      onAsk={onAsk}
    />,
  );

  const textarea = screen.getByLabelText('Ask assistant');
  fireEvent.change(textarea, {
    target: { value: 'What should I revise?' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));

  expect(onAsk).toHaveBeenCalledWith('What should I revise?', [], null);
  expect(textarea).toHaveValue('');
  expect(screen.getByText('What should I revise?')).toBeInTheDocument();
  expect(screen.queryByText('Focus the answer on Lyra.')).not.toBeInTheDocument();
  expect(screen.getByRole('status')).toHaveTextContent('Thinking through the current context...');
  expect(screen.getByRole('button', { name: 'Stop' })).toBeEnabled();

  resolveFirstAsk(response);
  expect(await screen.findByText('Focus the answer on Lyra.')).toBeInTheDocument();
  expect(screen.queryByRole('status')).not.toBeInTheDocument();
  expect(scrollTo).toHaveBeenCalled();
  expect(screen.getByText('Context used')).toBeInTheDocument();
  expect(screen.queryByText('Pinned by user')).not.toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: /Context used/ }));
  expect(screen.getByText('Pinned by user')).toBeInTheDocument();
  expect(screen.getByText('Document requests')).toBeInTheDocument();
  expect(screen.queryByText('Citadel')).not.toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: /Document requests/ }));
  expect(screen.getByText('Citadel')).toBeInTheDocument();
  expect(screen.getByText(/loaded into context/)).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Clear' }));
  expect(screen.getByRole('dialog', { name: 'Clear assistant chat?' })).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(screen.getByText('What should I revise?')).toBeInTheDocument();

  fireEvent.change(textarea, {
    target: { value: 'Are there details of her?' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));

  expect(onAsk).toHaveBeenLastCalledWith(
    'Are there details of her?',
    [
      expect.objectContaining({ role: 'user', text: 'What should I revise?' }),
      expect.objectContaining({ role: 'assistant', text: 'Focus the answer on Lyra.' }),
    ],
    null,
  );
  expect(screen.getByText('Are there details of her?')).toBeInTheDocument();

  resolveSecondAsk(secondResponse);
  expect(await screen.findByText('Use the previous Yuzuki answer.')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Clear' }));
  fireEvent.click(screen.getByRole('button', { name: 'Clear chat' }));
  expect(screen.getByText('No messages yet.')).toBeInTheDocument();
  expect(screen.queryByText('Use the previous Yuzuki answer.')).not.toBeInTheDocument();
  expect(screen.queryByText('Context used')).not.toBeInTheDocument();
});

/**
 * Covers the behavior where the app shows assistant progress task names without backend pass suffixes.
 */
it('shows assistant progress task names without backend pass suffixes', async () => {
  let resolveAsk: (value: AssistantChatResponse) => void = () => {};
  const onAsk = vi.fn().mockReturnValue(
    new Promise<AssistantChatResponse>((resolve) => {
      resolveAsk = resolve;
    }),
  );

  render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      onAsk={onAsk}
    />,
  );

  fireEvent.change(screen.getByLabelText('Ask assistant'), {
    target: { value: 'Run progress display' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));

  await waitFor(() => expect(assistantProgressListeners.length).toBeGreaterThan(0));
  await act(async () => {
    assistantProgressListeners[0]({
      request_id: 'assistant-progress-1',
      project_path: '/tmp/project',
      story_id: 'story-main',
      document_id: 'chapter-1',
      workflow: 'assistant_chat',
      task: 'model_pass',
      label: 'Assistant model pass 2',
      status: 'running',
      detail: 'Streaming response received.',
      pass_number: 2,
      attempt: null,
      task_elapsed_seconds: 5,
      overall_elapsed_seconds: 16,
    });
  });

  const status = screen.getByRole('status');
  expect(status).toHaveTextContent('Generate assistant response');
  expect(status).toHaveTextContent('Pass 2 · running');
  expect(status).not.toHaveTextContent('Assistant model pass 2');
  expect(status).not.toHaveTextContent('model pass');

  await act(async () => {
    resolveAsk(response);
  });
});

/**
 * Covers the behavior where the app renders stored assistant progress after the panel remounts.
 */
it('renders stored assistant progress after the panel remounts', () => {
  render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      loading
      nativeProgressListener={false}
      progressEvents={[
        {
          request_id: 'assistant-progress-remount',
          project_path: '/tmp/project',
          story_id: 'story-main',
          document_id: 'chapter-1',
          workflow: 'assistant_chat',
          task: 'model_pass',
          label: 'Assistant model pass 1',
          status: 'running',
          detail: 'Streaming response received.',
          pass_number: 1,
          attempt: null,
          task_elapsed_seconds: 7,
          overall_elapsed_seconds: 12,
          receivedAtMs: Date.now(),
        },
      ]}
      onAsk={vi.fn()}
    />,
  );

  const status = screen.getByRole('status');
  expect(status).toHaveTextContent('Generate assistant response');
  expect(status).toHaveTextContent('Pass 1 · running');
});

/**
 * Covers the behavior where the app sends the selected model profile with assistant questions.
 */
it('sends the selected model profile with assistant questions', () => {
  const onAsk = vi.fn().mockResolvedValue(response);

  render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      modelProfiles={modelProfiles}
      selectedModelProfileId="profile-hosted"
      onAsk={onAsk}
    />,
  );

  expect(screen.getByRole('button', { name: 'Assistant model profile' })).toHaveTextContent(
    'Hosted · hosted-model',
  );
  fireEvent.click(screen.getByRole('button', { name: 'Assistant model profile' }));
  expect(screen.getByRole('listbox', { name: 'Assistant model profiles' })).toBeInTheDocument();
  fireEvent.pointerDown(window.document.body);
  expect(
    screen.queryByRole('listbox', { name: 'Assistant model profiles' }),
  ).not.toBeInTheDocument();
  fireEvent.change(screen.getByLabelText('Ask assistant'), {
    target: { value: 'Use the selected model' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));

  expect(onAsk).toHaveBeenCalledWith('Use the selected model', [], 'profile-hosted');
});

/**
 * Covers the behavior where the app shows staged broad rewrite summaries without raw response JSON.
 */
it('shows staged broad rewrite summaries without raw response JSON', async () => {
  const stagedEdit = {
    id: 'assistant_full_doc',
    workflow: 'assistant_chat' as const,
    title: 'Assistant edit staged',
    explanation: 'I staged a full-document rewrite. Review it in the editor.',
    rangeStart: 0,
    rangeEnd: document.content.length,
    originalText: document.content,
    replacementText: '# Chapter 1\n\nLyra reached the changed Citadel.',
    hunks: [
      {
        id: 'assistant_full_doc_hunk_1',
        rangeStart: 0,
        rangeEnd: document.content.length,
        originalText: document.content,
        replacementText: '# Chapter 1\n\nLyra reached the changed Citadel.',
        status: 'pending' as const,
      },
    ],
  };
  const stagedResponse: AssistantChatResponse = {
    ...response,
    assistant_message: {
      ...response.assistant_message,
      id: 'assistant_full_doc',
      text: 'I staged a full-document rewrite. Review it in the editor.',
    },
    parsed_response: {
      ...response.parsed_response,
      user_visible_text: 'I staged a full-document rewrite. Review it in the editor.',
    },
    staged_edit: stagedEdit,
  };
  const onAsk = vi.fn().mockResolvedValue(stagedResponse);
  const onStagedEditProposal = vi.fn();

  render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      onAsk={onAsk}
      onStagedEditProposal={onStagedEditProposal}
    />,
  );

  fireEvent.change(screen.getByLabelText('Ask assistant'), {
    target: { value: 'Revamp the story' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));

  expect(
    await screen.findByText('I staged a full-document rewrite. Review it in the editor.'),
  ).toBeInTheDocument();
  expect(screen.getByText('Changes ready')).toBeInTheDocument();
  expect(screen.queryByText('"workflow"')).not.toBeInTheDocument();
  expect(screen.queryByText('stage_manuscript_text')).not.toBeInTheDocument();
  expect(onStagedEditProposal).toHaveBeenCalledWith(
    stagedEdit,
    stagedResponse.prepared_request.active_document,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Review changes' }));
  expect(onStagedEditProposal).toHaveBeenLastCalledWith(stagedEdit);
});

/**
 * Covers the behavior where the app loads a selected passage draft without submitting it.
 */
it('loads a selected passage draft without submitting it', async () => {
  const onAsk = vi.fn();

  const { rerender } = render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      onAsk={onAsk}
    />,
  );

  rerender(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      draftQuestion={'Answer about this selected passage.\n\nLyra'}
      draftQuestionRevision={1}
      onAsk={onAsk}
    />,
  );

  const textarea = screen.getByLabelText('Ask assistant');
  expect(textarea).toHaveValue('Answer about this selected passage.\n\nLyra');
  expect(onAsk).not.toHaveBeenCalled();
  await waitFor(() => expect(textarea).toHaveFocus());
});

/**
 * Covers the behavior where the app stops a pending assistant request and ignores its late response.
 */
it('stops a pending assistant request and ignores its late response', async () => {
  let resolveAsk: (value: AssistantChatResponse) => void = () => {};
  const onAsk = vi.fn().mockReturnValue(
    new Promise<AssistantChatResponse>((resolve) => {
      resolveAsk = resolve;
    }),
  );

  render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      onAsk={onAsk}
    />,
  );

  fireEvent.change(screen.getByLabelText('Ask assistant'), {
    target: { value: 'Stop this request' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));

  expect(screen.getByRole('status')).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Stop' }));

  expect(screen.queryByRole('status')).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Ask' })).toBeDisabled();

  resolveAsk(response);
  await Promise.resolve();
  expect(screen.queryByText('Focus the answer on Lyra.')).not.toBeInTheDocument();
});

/**
 * Covers the behavior where the app delegates stopping controlled assistant requests.
 */
it('delegates stopping controlled assistant requests', () => {
  const onStopRequest = vi.fn();

  render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      loading
      onAsk={vi.fn()}
      onStopRequest={onStopRequest}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Stop' }));

  expect(onStopRequest).toHaveBeenCalledTimes(1);
});

/**
 * Covers the behavior where the app shows assistant request failures inside the assistant panel.
 */
it('shows assistant request failures inside the assistant panel', async () => {
  const onAsk = vi
    .fn()
    .mockRejectedValue(new Error('Assistant response was not valid structured JSON'));

  render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      onAsk={onAsk}
    />,
  );

  fireEvent.change(screen.getByLabelText('Ask assistant'), {
    target: { value: 'Test' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));

  expect(await screen.findByText(/Operation failed/)).toBeInTheDocument();
  expect(screen.getByText(/Assistant response was not valid structured JSON/)).toBeInTheDocument();
  expect(screen.queryByText('No messages yet.')).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Retry' })).toBeInTheDocument();
});

/**
 * Covers the behavior where the app retries failed assistant requests from the error message.
 */
it('retries failed assistant requests from the error message', async () => {
  const onAsk = vi.fn().mockRejectedValue(new Error('Endpoint timed out'));

  render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      onAsk={onAsk}
    />,
  );

  fireEvent.change(screen.getByLabelText('Ask assistant'), {
    target: { value: 'Try this again' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));

  const retry = await screen.findByRole('button', { name: 'Retry' });
  fireEvent.change(screen.getByLabelText('Ask assistant'), {
    target: { value: 'A different question in progress' },
  });
  fireEvent.click(retry);

  await waitFor(() => expect(onAsk).toHaveBeenCalledTimes(2));
  expect(onAsk).toHaveBeenLastCalledWith('Try this again', [], null);
  expect(screen.getByLabelText('Ask assistant')).toHaveValue('A different question in progress');
});

/** Interleaved operation events must never mix drafts or resurrect a finished stream. */
it('isolates per-session deltas and ignores stale or duplicate terminal events', () => {
  const state = {
    operationId: 'request-a',
    sessionId: 'session-a',
    targetId: 'chapter-1',
    sequence: -1,
    workflow: 'chat' as const,
    phase: 'starting',
    text: '',
    warning: '',
    terminal: null,
  };
  const event = {
    operation_id: state.operationId,
    session_id: state.sessionId,
    target_id: state.targetId,
    sequence: 1,
    phase: 'drafting',
    kind: 'delta' as const,
    payload: { text: 'Opening words' },
  };
  const drawn = acceptAiEvent(state, event);
  expect(drawn.text).toEqual('Opening words');
  for (const stray of [
    { session_id: 'another' },
    { target_id: 'chapter-2' },
    { operation_id: 'request-b' },
    { sequence: 0 },
  ]) {
    expect(acceptAiEvent(drawn, { ...event, sequence: 2, ...stray })).toBe(drawn);
  }
  const ended = acceptAiEvent(drawn, {
    ...event,
    kind: 'terminal',
    sequence: 2,
    payload: { status: 'failed' },
  });
  expect(ended.text).toEqual('');
  expect(ended.terminal).toBe('failed');
  expect(
    acceptAiEvent(ended, {
      ...event,
      kind: 'terminal',
      sequence: 3,
      payload: { status: 'complete' },
    }),
  ).toBe(ended);
  expect(acceptAiEvent(ended, { ...event, sequence: 4 })).toBe(ended);
});

/** Provisional stream text must be visible without forming proposals or announcing every token. */
it('displays provisional text separately and gives keyboard users a Stop control', () => {
  const stop = vi.fn();
  const staged = vi.fn();
  render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      loading
      onAsk={vi.fn()}
      onStopRequest={stop}
      onStagedEditProposal={staged}
      operationProgress={{
        operationId: 'op',
        sessionId: 's',
        targetId: document.document_id,
        sequence: 1,
        workflow: 'chat',
        phase: 'drafting',
        text: 'Provisional phrase',
        warning: '',
        terminal: null,
      }}
    />,
  );
  const partial = screen.getByText('Provisional phrase');
  expect(partial.closest('[role="status"]')).toBeNull();
  expect(staged).not.toHaveBeenCalled();
  const button = screen.getByRole('button', { name: 'Stop' });
  button.focus();
  expect(button).toHaveFocus();
  fireEvent.click(button);
  expect(stop).toHaveBeenCalledOnce();
});

/** Cancelling disclosure leaves the question editable and out of subsequent chat history. */
it('restores the composer after a cancelled preview', async () => {
  render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      onAsk={vi.fn().mockRejectedValue(new AiPreviewCancelled())}
    />,
  );
  const composer = screen.getByLabelText('Ask assistant');
  fireEvent.change(composer, { target: { value: 'Keep my unsent question' } });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));
  await waitFor(() => expect(composer).toHaveValue('Keep my unsent question'));
  expect(screen.queryByRole('button', { name: 'Retry' })).not.toBeInTheDocument();
  expect(screen.getByText('No messages yet.')).toBeInTheDocument();
});

/** Evidence navigation stays local, with only role and text eligible for a later conversation. */
it('opens the verified source of an answer without attaching its evidence to history', async () => {
  const anchor = {
    source: {
      project_id: 'project-1',
      kind: 'manuscript' as const,
      story_id: 'b',
      document_id: 'chapter-1',
    },
    field: 'body',
    version: 'v',
    start: 0,
    end: 4,
    quote: 'Lyra',
    before: '',
    after: ' leaves.',
    title: 'Opening',
    story_name: 'Second',
  };
  const reply = {
    ...response,
    parsed_response: {
      ...response.parsed_response,
      metadata: { evidence: [{ anchor, reason: 'Exact term' }] },
    },
  };
  const onOpenCitation = vi.fn();
  render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      onAsk={async () => reply}
      onOpenCitation={onOpenCitation}
    />,
  );
  fireEvent.change(screen.getByLabelText('Ask assistant'), { target: { value: 'Where?' } });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));
  fireEvent.click(await screen.findByRole('button', { name: /Open source 1 · Second · Opening/ }));
  expect(onOpenCitation).toHaveBeenCalledWith(anchor);
  expect(screen.getByText('Exact term')).toBeInTheDocument();
});

it('only contributes a successful attempt to a later independent chat', () => {
  const stopped = assistantMessagesWithUser([], 'Stopped private prompt');
  const failed = assistantMessagesWithError(
    assistantMessagesWithUser(stopped, 'Failed private prompt'),
    new Error('Unavailable'),
  );
  const partial = assistantMessagesWithAssistant(
    assistantMessagesWithUser(failed, 'Incomplete private prompt'),
    { ...response, parsed_response: { ...response.parsed_response, status: 'partial' } },
  );
  expect(assistantConversationTurnsForRequest(partial)).toEqual([]);
  const complete = assistantMessagesWithAssistant(
    assistantMessagesWithUser(partial, 'New question'),
    response,
  );
  expect(assistantConversationTurnsForRequest(complete)).toEqual([
    { role: 'user', text: 'New question' },
    { role: 'assistant', text: response.assistant_message.text },
  ]);
});
