/**
 * Tests Assistant chat decomposed rewrite behavior for the ai feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Assistant Chat Decomposed Rewrite.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { AssistantChatView } from './assistant-chat';
import type { AssistantChatResponse } from './assistant-chat.types';

/**
 * Stores the document value used by the Assistant chat decomposed rewrite workflow.
 */
const document = {
  story_id: 'story-main',
  document_id: 'chapter-1',
  title: 'Chapter 1',
  content: '# Scene 1\nAiko waved.',
  word_count: 5,
  scene_count: 1,
  last_saved_at: null,
};

/**
 * Stores the response value used by the Assistant chat decomposed rewrite workflow.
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
    text: 'I decomposed the broad rewrite and staged 1 section edit.',
    created_at: '2026-05-17T00:00:00Z',
  },
  parsed_response: {
    workflow: 'assistant_chat',
    status: 'success',
    user_visible_text: 'I decomposed the broad rewrite and staged 1 section edit.',
    proposed_actions: [],
    metadata: { summary: 'Decomposed broad Assistant rewrite' },
    warnings: [],
    errors: [],
  },
  prepared_request: {
    workflow: 'assistant_decomposed_rewrite',
    instruction_template_id: 'assistant-rewrite-section-v1',
    active_document: {
      story_id: 'story-main',
      document_id: 'chapter-1',
      title: 'Chapter 1',
      excerpt: '# Scene 1\nAiko waved.',
      word_count: 5,
      scene_count: 1,
    },
    context_plan: {
      id: 'context_plan_chapter-1_assistant_chat',
      workflow: 'assistant_decomposed_rewrite',
      included: [],
      excluded: [],
      truncated: [],
      estimated_input_tokens: 10,
      limit: 32768,
    },
    context_candidates: [],
    messages: [],
  },
  retrieval_steps: [],
  decomposed_rewrite: {
    status: 'success',
    phases: [
      { phase: 'analyze', status: 'success', summary: 'Model marked 1 affected section.' },
      { phase: 'plan', status: 'success', summary: 'Planned 1 section rewrite.' },
      {
        phase: 'assemble',
        status: 'success',
        summary: 'Assembled 1 section rewrite into staged diff hunks.',
      },
    ],
    planned_sections: [
      {
        section_id: 'section-1',
        title: 'Scene 1',
        range_start: 0,
        range_end: 22,
        reason: 'Premise rewrite affects this section.',
      },
    ],
    section_traces: [
      {
        section_id: 'section-1',
        title: 'Scene 1',
        range_start: 0,
        range_end: 22,
        status: 'success',
        attempts: 1,
        summary: 'Section rewrite validated.',
        validation_errors: [],
      },
    ],
    warnings: [],
    errors: [],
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
 * Covers the behavior where the app shows decomposed broad rewrite trace after the assistant response.
 */
it('shows decomposed broad rewrite trace after the assistant response', async () => {
  render(
    <AssistantChatView
      activeDocument={document}
      contextCandidates={[]}
      messages={[]}
      onAsk={vi.fn().mockResolvedValue(response)}
    />,
  );

  fireEvent.change(screen.getByLabelText('Ask assistant'), {
    target: { value: 'Revamp the story premise.' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));

  expect(
    await screen.findByText('I decomposed the broad rewrite and staged 1 section edit.'),
  ).toBeInTheDocument();
  expect(screen.getByText('Broad rewrite')).toBeInTheDocument();
  expect(screen.queryByText('Section rewrite validated.')).not.toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: /Broad rewrite/ }));

  expect(screen.getByText('analyze')).toBeInTheDocument();
  expect(screen.getByText('Scene 1')).toBeInTheDocument();
  expect(screen.getByText('Section rewrite validated.')).toBeInTheDocument();
});
