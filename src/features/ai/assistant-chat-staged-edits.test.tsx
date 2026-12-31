/**
 * Tests Assistant chat staged edits behavior for the ai feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Assistant Chat Staged Edits.
 */
import { fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { AssistantChatView } from './assistant-chat';
import { assistantStagedEditFromResponse } from './assistant-chat.store';
import type { AssistantChatResponse } from './assistant-chat.types';
import { bindReviewOrigin, ReviewProgress } from './inline-suggestion-review.progress';

/**
 * Stores the active Document value used by the Assistant chat staged edits workflow.
 */
const activeDocument = {
  story_id: 'story-main',
  document_id: 'chapter-1',
  title: 'Chapter 1',
  content: 'The bell rang quickly.',
  word_count: 4,
  scene_count: 0,
  last_saved_at: null,
};

/**
 * Stores the response value used by the Assistant chat staged edits workflow.
 */
const response: AssistantChatResponse = {
  conversation: {
    id: 'conversation_chapter-1',
    project_id: 'project-1',
    active_document_id: 'chapter-1',
    messages: [],
  },
  assistant_message: {
    id: 'assistant_chapter-1_edit',
    role: 'assistant',
    text: 'I staged a slower bell action.',
    created_at: '2026-05-17T00:00:00Z',
  },
  parsed_response: {
    workflow: 'assistant_chat',
    status: 'success',
    user_visible_text: 'I staged a slower bell action.',
    proposed_actions: [
      {
        action_type: 'stage_manuscript_text',
        original_text: 'rang quickly',
        replacement_text: 'tolled once, slowly',
      },
    ],
    metadata: {},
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
      excerpt: 'The bell rang quickly.',
      word_count: 4,
      scene_count: 0,
    },
    context_plan: {
      id: 'context_plan_chapter-1_assistant_chat',
      workflow: 'assistant_chat',
      included: [],
      excluded: [],
      truncated: [],
      estimated_input_tokens: 24,
      limit: 32768,
    },
    context_candidates: [],
    messages: [],
  },
  retrieval_steps: [],
  staged_edit: {
    id: 'assistant_edit_chapter-1_9_21',
    workflow: 'assistant_chat',
    title: 'Assistant edit staged',
    explanation: 'I staged a slower bell action.',
    rangeStart: 9,
    rangeEnd: 21,
    originalText: 'rang quickly',
    replacementText: 'tolled once, slowly',
    hunks: [
      {
        id: 'assistant_edit_chapter-1_9_21_hunk_1',
        rangeStart: 9,
        rangeEnd: 21,
        originalText: 'rang quickly',
        replacementText: 'tolled once, slowly',
        status: 'pending',
      },
    ],
  },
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
 * Covers the behavior where the app extracts staged edit proposals from assistant responses.
 */
it('extracts staged edit proposals from assistant responses', () => {
  expect(assistantStagedEditFromResponse(response)?.replacementText).toBe('tolled once, slowly');
  expect(assistantStagedEditFromResponse({ ...response, staged_edit: null })).toBeNull();
});

/**
 * Covers the behavior where the app shows and forwards staged assistant edits without applying them directly.
 */
it('shows and forwards staged assistant edits without applying them directly', async () => {
  const onAsk = vi.fn().mockResolvedValue(response);
  const onStagedEditProposal = vi.fn();

  render(
    <AssistantChatView
      activeDocument={activeDocument}
      contextCandidates={[]}
      messages={[]}
      onAsk={onAsk}
      onStagedEditProposal={onStagedEditProposal}
    />,
  );

  fireEvent.change(screen.getByLabelText('Ask assistant'), {
    target: { value: 'Rewrite the bell action.' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));

  expect(await screen.findByText('I staged a slower bell action.')).toBeInTheDocument();
  expect(screen.getByText('Changes ready')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Review changes' })).toBeInTheDocument();
  expect(onStagedEditProposal).toHaveBeenCalledWith(
    response.staged_edit,
    response.prepared_request.active_document,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Review changes' }));
  await waitFor(() => expect(onStagedEditProposal).toHaveBeenCalledTimes(2));
  expect(onStagedEditProposal).toHaveBeenNthCalledWith(2, response.staged_edit);
});

/**
 * Covers the behavior where the app keeps controlled staged edit summaries after the assistant panel remounts.
 */
it('keeps controlled staged edit summaries after the assistant panel remounts', () => {
  const onAsk = vi.fn();
  const messages = [
    {
      id: 'user_chapter-1_edit',
      role: 'user' as const,
      text: 'Rewrite the bell action.',
      created_at: '2026-05-17T00:00:00Z',
    },
    response.assistant_message,
  ];
  const stagedEditKey = `${response.assistant_message.id}-${response.assistant_message.created_at}-1`;
  const stagedEditsByMessageKey = {
    [stagedEditKey]: response.staged_edit!,
  };

  const { unmount } = render(
    <AssistantChatView
      activeDocument={activeDocument}
      contextCandidates={[]}
      messages={messages}
      stagedEditsByMessageKey={stagedEditsByMessageKey}
      onAsk={onAsk}
      onStagedEditsChange={vi.fn()}
    />,
  );

  expect(screen.getByText('Changes ready')).toBeInTheDocument();
  unmount();

  render(
    <AssistantChatView
      activeDocument={activeDocument}
      contextCandidates={[]}
      messages={messages}
      stagedEditsByMessageKey={stagedEditsByMessageKey}
      onAsk={onAsk}
      onStagedEditsChange={vi.fn()}
    />,
  );

  expect(screen.getByText('Changes ready')).toBeInTheDocument();
});

/**
 * Covers the behavior where the app does not attach the latest staged edit to earlier assistant messages with duplicate
 * ids.
 */
it('does not attach the latest staged edit to earlier assistant messages with duplicate ids', async () => {
  const plainResponse: AssistantChatResponse = {
    ...response,
    assistant_message: {
      ...response.assistant_message,
      id: 'assistant_chapter-1_duplicate',
      text: 'Plain answer without a staged edit.',
    },
    parsed_response: {
      ...response.parsed_response,
      user_visible_text: 'Plain answer without a staged edit.',
      proposed_actions: [],
    },
    staged_edit: null,
  };
  const stagedResponse: AssistantChatResponse = {
    ...response,
    assistant_message: {
      ...response.assistant_message,
      id: 'assistant_chapter-1_duplicate',
      text: 'I staged a follow-up edit.',
    },
  };
  const onAsk = vi.fn().mockResolvedValueOnce(plainResponse).mockResolvedValueOnce(stagedResponse);

  render(
    <AssistantChatView
      activeDocument={activeDocument}
      contextCandidates={[]}
      messages={[]}
      onAsk={onAsk}
    />,
  );

  fireEvent.change(screen.getByLabelText('Ask assistant'), {
    target: { value: 'Answer first.' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));
  const plainMessage = (await screen.findByText('Plain answer without a staged edit.')).closest(
    '.assistant-message',
  );

  fireEvent.change(screen.getByLabelText('Ask assistant'), {
    target: { value: 'Stage the edit.' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));
  const stagedMessage = (await screen.findByText('I staged a follow-up edit.')).closest(
    '.assistant-message',
  );

  expect(plainMessage).not.toBeNull();
  expect(stagedMessage).not.toBeNull();
  expect(within(plainMessage as HTMLElement).queryByText('Changes ready')).not.toBeInTheDocument();
  expect(within(stagedMessage as HTMLElement).getByText('Changes ready')).toBeInTheDocument();
  expect(screen.getAllByText('Changes ready')).toHaveLength(1);
});
/** Partial responses may carry draft hunks but must never offer a review action. */
it('withholds incomplete and truncated edit proposals', () => {
  for (const status of [
    'partial',
    'truncated',
    'interrupted',
    'unknown',
    'cancelled',
    'failed',
    'refused',
  ]) {
    expect(
      assistantStagedEditFromResponse({
        ...response,
        parsed_response: { ...response.parsed_response, status },
      }),
    ).toBeNull();
  }
});
/** Dismissing literary guidance preserves the proposal. Only an explicit action asks again. */
it('separates optional advice from rejection and manual regeneration', async () => {
  const onAsk = vi.fn().mockResolvedValue({
    ...response,
    parsed_response: {
      ...response.parsed_response,
      metadata: { validation_concerns: ['Check the tone.'] },
      warnings: ['provider-marker'],
    },
  });
  render(
    <AssistantChatView
      activeDocument={activeDocument}
      contextCandidates={[]}
      messages={[]}
      onAsk={onAsk}
    />,
  );
  fireEvent.change(screen.getByLabelText('Ask assistant'), {
    target: { value: 'Review this sentence.' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));
  expect(await screen.findByText('Check the tone.')).toBeInTheDocument();
  expect(screen.queryByText('provider-marker')).not.toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Dismiss advice' }));
  expect(screen.queryByText('Check the tone.')).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Review changes' })).toBeEnabled();
  expect(onAsk).toHaveBeenCalledTimes(1);
  fireEvent.click(screen.getByRole('button', { name: 'Regenerate' }));
  await waitFor(() => expect(onAsk).toHaveBeenCalledTimes(2));
  expect(onAsk.mock.calls[1][0]).toBe('Review this sentence.');
  expect(onAsk.mock.calls[1][1]).toEqual([]);
});

/** A retained chat response is useful context, never an invitation to apply a finished diff. */
it('leaves a completed review visible without an actionable old message button', () => {
  const session = new ReviewProgress();
  const pending = bindReviewOrigin(
    { ...response.staged_edit!, targetId: 'original' },
    activeDocument.content,
  );
  session.remember(pending);
  session.finish(pending, 'rejected');
  const message = response.assistant_message;
  const stored = { [message.id + '-' + message.created_at + '-0']: pending };
  const props = {
    activeDocument,
    contextCandidates: [],
    messages: [message],
    onStagedEditsChange: vi.fn(),
    onAsk: vi.fn(),
  };
  const ui = render(
    <AssistantChatView {...props} stagedEditsByMessageKey={session.messages(stored, 'original')} />,
  );
  expect(screen.getByText('Review complete')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Review changes' })).not.toBeInTheDocument();
  ui.rerender(
    <AssistantChatView {...props} stagedEditsByMessageKey={session.messages(stored, 'reloaded')} />,
  );
  expect(screen.getByText('Earlier draft')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Review changes' })).not.toBeInTheDocument();
});
