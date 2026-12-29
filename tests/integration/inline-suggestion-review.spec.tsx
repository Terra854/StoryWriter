/**
 * Covers the Inline suggestion review workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import * as React from 'react';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

vi.mock('../../src/shared/components/ManuscriptEditor', () => ({
  ManuscriptEditor: ({
    value,
    onChange,
    onCursorPositionChange,
    ariaLabel,
    className,
  }: {
    value: string;
    onChange: (value: string) => void;
    onCursorPositionChange: (position: unknown) => void;
    ariaLabel: string;
    className?: string;
  }) => (
    <textarea
      aria-label={ariaLabel}
      className={className}
      value={value}
      onChange={(event) => onChange(event.target.value)}
      onSelect={(event) => {
        const target = event.currentTarget;
        const start = target.selectionStart;
        const end = target.selectionEnd;
        onCursorPositionChange({
          line: 1,
          column: end + 1,
          offset: end,
          selectionStart: start,
          selectionEnd: end,
          selectedText: value.slice(start, end),
          selectionRect: {
            left: 80,
            top: 120,
            right: 170,
            bottom: 140,
            width: 90,
            height: 20,
          },
        });
      }}
    />
  ),
}));

/**
 * Stores the workspace value used by the Inline suggestion review workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Inline Review Project',
  root_path: '/tmp/inline-review-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  active_tab_id: null,
  open_tabs: [],
  tabs_initialized: false,
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Inline Review Project',
      kind: 'novel',
      status: 'draft',
      logline: '',
      timeline_anchor: null,
      display_order: 0,
    },
  ],
  documents: [
    {
      id: 'chapter-1',
      story_id: 'story-main',
      title: 'Chapter 1',
      kind: 'chapter',
      status: 'draft',
      content_path: '',
      metadata_path: '',
      display_order: 0,
      word_count: 4,
      scene_count: 0,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
  ],
  world_categories: [],
  world_entries: [],
};

/**
 * Stores the active Document value used by the Inline suggestion review workflow.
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
 * Stores the model Profiles value used by the Inline suggestion review workflow.
 */
const modelProfiles = [
  {
    id: 'profile-local',
    name: 'Local test model',
    model_service_address: 'http://localhost:8001',
    model_name: 'test-model',
    request_mode: 'openai_compatible',
    context_limit: 32768,
    api_key: null,
    temperature_defaults: { drafting: 0.8, editing: 0.45, analysis: 0.2 },
    decomposition_enabled: false,
    supports_json_response_format: true,
    structured_output_reliability: 'good',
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
 * Renders or coordinates assistant Edit Response for the Inline suggestion review UI flow.
 */
function assistantEditResponse(originalText = 'rang quickly') {
  return {
    assistant_message: {
      id: `assistant_chapter-1_edit_${originalText.replace(/\W+/g, '_')}`,
      role: 'assistant',
      text: 'I staged a slower bell action.',
      created_at: '2026-05-17T00:00:00Z',
    },
    parsed_response: {
      workflow: 'assistant_chat',
      status: 'success',
      user_visible_text: 'I staged a slower bell action.',
      proposed_actions: [],
      metadata: {},
      warnings: [],
      errors: [],
    },
    prepared_request: {
      context_plan: {
        id: 'context_plan_chapter-1_assistant_chat',
        workflow: 'assistant_chat',
        included: [],
        excluded: [],
        truncated: [],
        estimated_input_tokens: 30,
        limit: 32768,
      },
      context_candidates: [],
    },
    staged_edit: {
      id: 'assistant_edit_chapter-1_9_21',
      workflow: 'assistant_chat',
      title: 'Assistant edit staged',
      explanation: 'I staged a slower bell action.',
      rangeStart: 9,
      rangeEnd: 21,
      originalText,
      replacementText: 'tolled once, slowly',
      hunks: [
        {
          id: 'assistant_edit_chapter-1_9_21_hunk_1',
          rangeStart: 9,
          rangeEnd: 21,
          originalText,
          replacementText: 'tolled once, slowly',
          status: 'pending',
        },
      ],
    },
  };
}

/**
 * Renders or coordinates selection Edit Response for the Inline suggestion review UI flow.
 */
function selectionEditResponse() {
  return {
    parsed_response: {
      workflow: 'rewrite',
      status: 'success',
      user_visible_text: 'tolled once, slowly',
      proposed_actions: [
        {
          action_type: 'stage_manuscript_text',
          replacement_text: 'tolled once, slowly',
        },
      ],
      metadata: {},
      warnings: [],
      errors: [],
    },
    prepared_request: {
      workflow: 'rewrite',
      instruction_template_id: 'rewrite-selection-v1',
      active_document: {
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        excerpt: 'The bell rang quickly.',
        word_count: 4,
        scene_count: 0,
      },
      document_catalog: [],
      context_plan: {
        id: 'context_plan_chapter-1_rewrite',
        workflow: 'rewrite',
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
    suggestion: {
      id: 'selection_rewrite',
      workflow: 'rewrite',
      title: 'Rewrite staged',
      explanation: 'tolled once, slowly',
      rangeStart: 9,
      rangeEnd: 21,
      originalText: 'rang quickly',
      replacementText: 'tolled once, slowly',
      hunks: [
        {
          id: 'selection_rewrite_hunk_1',
          rangeStart: 9,
          rangeEnd: 21,
          originalText: 'rang quickly',
          replacementText: 'tolled once, slowly',
          status: 'pending',
        },
      ],
    },
  };
}

/**
 * Covers the behavior where the app does not preview assistant staged edits when the target text no longer matches.
 */
it('does not preview assistant staged edits when the target text no longer matches', async () => {
  const onAskAssistant = vi.fn().mockResolvedValue(assistantEditResponse('absent text'));

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{
        id: 'project-1',
        name: 'Inline Review Project',
        path: '/tmp/inline-review-project',
      }}
      workspace={workspace}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="The bell rang quickly."
      onAskAssistant={onAskAssistant}
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));
  const rightPanel = container.querySelector('.assistant-chat-panel') as HTMLElement;
  fireEvent.change(within(rightPanel).getByLabelText('Ask assistant'), {
    target: { value: 'Stage an edit.' },
  });
  fireEvent.click(within(rightPanel).getByRole('button', { name: 'Ask' }));

  expect(
    await screen.findByText(
      "Staged diff can't be previewed because the document text changed. Ask the assistant to regenerate it.",
    ),
  ).toBeInTheDocument();
  expect(screen.queryByText('AI edit staged')).not.toBeInTheDocument();
});

/**
 * Covers the behavior where the app blocks accepting staged edits after the user changes the target text.
 */
it('blocks accepting staged edits after the user changes the target text', async () => {
  const onDocumentChange = vi.fn();
  const onRunSelectionEdit = vi.fn().mockResolvedValue(selectionEditResponse());

  function ReviewHarness() {
    const [content, setContent] = React.useState('The bell rang quickly.');
    return (
      <StoryWriterWorkspace
        project={{
          id: 'project-1',
          name: 'Inline Review Project',
          path: '/tmp/inline-review-project',
        }}
        workspace={workspace}
        activeDocument={activeDocument}
        documentTitle="Chapter 1"
        documentContent={content}
        onDocumentChange={(nextContent: string) => {
          onDocumentChange(nextContent);
          setContent(nextContent);
        }}
        onRunSelectionEdit={onRunSelectionEdit}
        modelProfiles={modelProfiles}
        activeModelProfileId="profile-local"
      />
    );
  }

  renderApp(<ReviewHarness />);

  const editor = screen.getByLabelText('Manuscript editor');
  const selectableEditor = editor as unknown as {
    setSelectionRange: (start: number, end: number) => void;
  };
  selectableEditor.setSelectionRange(9, 21);
  fireEvent.select(editor);
  fireEvent.click(screen.getByRole('button', { name: 'Rewrite' }));

  expect(await screen.findByText('Changes ready')).toBeInTheDocument();

  fireEvent.change(editor, { target: { value: 'The bell chimed brightly.' } });
  await waitFor(() =>
    expect(onDocumentChange).toHaveBeenLastCalledWith('The bell chimed brightly.'),
  );

  fireEvent.click(screen.getByRole('button', { name: 'Accept all' }));

  expect(
    await screen.findByText(
      "Staged diff can't be applied because the document text changed. Ask the assistant to regenerate it.",
    ),
  ).toBeInTheDocument();
  expect(onDocumentChange).not.toHaveBeenCalledWith('The bell tolled once, slowly.');
});

// The manuscript stays untouched while a local correction is previewed. A deliberate
// decision to keep the repeated punctuation still applies the exact supplied proposal.
it.each([true, false])(
  'reviews a joined rewrite before accepting it (correction %s)',
  async (correct) => {
    const response = selectionEditResponse();
    response.suggestion.replacementText = response.suggestion.hunks[0].replacementText = 'tolled.';
    const onRunSelectionEdit = vi.fn().mockResolvedValue(response);
    const onDocumentChange = vi.fn();
    renderApp(
      <StoryWriterWorkspace
        project={{ id: 'project-1', name: 'Review', path: '/tmp/inline-review-project' }}
        workspace={workspace}
        activeDocument={activeDocument}
        documentTitle="Chapter 1"
        documentContent="The bell rang quickly."
        onDocumentChange={onDocumentChange}
        onRunSelectionEdit={onRunSelectionEdit}
        modelProfiles={modelProfiles}
        activeModelProfileId="profile-local"
      />,
    );
    const editor = screen.getByLabelText('Manuscript editor') as React.ComponentRef<'textarea'>;
    editor.setSelectionRange(9, 21);
    fireEvent.select(editor);
    fireEvent.click(screen.getByRole('button', { name: 'Rewrite' }));
    const preview = await screen.findByRole('region', { name: 'Joined text preview' });
    expect(preview).toHaveTextContent('The bell tolled..');
    expect(within(preview).getByRole('alert')).toHaveTextContent('punctuation');
    expect(screen.queryByRole('button', { name: 'Accept all' })).toBeNull();
    if (correct) {
      fireEvent.click(within(preview).getByRole('button', { name: 'Preview correction' }));
      const next = await screen.findByRole('button', { name: 'Accept all' });
      expect(screen.getByRole('region', { name: 'Joined text preview' })).not.toHaveTextContent(
        'tolled..',
      );
      expect(onDocumentChange).not.toHaveBeenCalled();
      fireEvent.click(next);
    } else {
      fireEvent.click(within(preview).getByRole('button', { name: 'Accept all as shown' }));
    }
    // Acceptance waits for evidence freshness before checking the displayed joins.
    await waitFor(() =>
      expect(onDocumentChange).toHaveBeenCalledExactlyOnceWith(
        correct ? 'The bell tolled.' : 'The bell tolled..',
        expect.objectContaining({ revisionSource: 'ai_assisted' }),
      ),
    );
    expect(onRunSelectionEdit).toHaveBeenCalledTimes(1);
  },
);
