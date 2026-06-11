/**
 * Covers the Assistant chat decomposed rewrite workflow at the React integration layer. These
 * tests document the expected user flow and component collaboration.
 */
import { fireEvent, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { AssistantChatView } from '../../src/features/ai/assistant-chat';
import type { AssistantChatResponse } from '../../src/features/ai/assistant-chat.types';
import { renderApp } from './renderApp';

/**
 * Stores the active Document value used by the Assistant chat decomposed rewrite workflow.
 */
const activeDocument = {
  story_id: 'story-main',
  document_id: 'chapter-1',
  title: 'Chapter 1',
  content: '# Scene 1\nAiko waved.',
  word_count: 5,
  scene_count: 1,
  last_saved_at: null,
};

/**
 * Covers the behavior where the app renders a decomposed broad rewrite result as staged assistant output.
 */
it('renders a decomposed broad rewrite result as staged assistant output', async () => {
  const response = {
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
      metadata: {},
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
        excerpt: activeDocument.content,
        word_count: 5,
        scene_count: 1,
      },
      context_plan: {
        id: 'context_plan_chapter-1_assistant_decomposed_rewrite',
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
    staged_edit: {
      id: 'assistant_edit_chapter-1_0_22_1',
      workflow: 'assistant_chat',
      title: 'Assistant edit staged',
      explanation: 'I decomposed the broad rewrite and staged 1 section edit.',
      rangeStart: 0,
      rangeEnd: 22,
      originalText: activeDocument.content,
      replacementText: '# Scene 1\nYuzuki carried Aiko as memory.',
      hunks: [],
    },
    decomposed_rewrite: {
      status: 'success',
      phases: [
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
  } satisfies AssistantChatResponse;

  const onStagedEditProposal = vi.fn();
  renderApp(
    <AssistantChatView
      activeDocument={activeDocument}
      contextCandidates={[]}
      messages={[]}
      onAsk={vi.fn().mockResolvedValue(response)}
      onStagedEditProposal={onStagedEditProposal}
    />,
  );

  fireEvent.change(screen.getByLabelText('Ask assistant'), {
    target: { value: 'Revamp the story premise.' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));

  expect(
    await screen.findByText('I decomposed the broad rewrite and staged 1 section edit.'),
  ).toBeInTheDocument();
  expect(onStagedEditProposal).toHaveBeenCalledWith(response.staged_edit, expect.anything());
  expect(screen.getByText('Broad rewrite')).toBeInTheDocument();
});
