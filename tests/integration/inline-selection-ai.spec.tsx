/**
 * Covers the Inline selection ai workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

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
            right: 160,
            bottom: 140,
            width: 80,
            height: 20,
          },
        });
      }}
    />
  ),
}));

/**
 * Stores the workspace value used by the Inline selection ai workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Selection AI Project',
  root_path: '/tmp/selection-ai-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  active_tab_id: null,
  open_tabs: [],
  tabs_initialized: false,
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Selection AI Project',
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
 * Stores the active Document value used by the Inline selection ai workflow.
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
 * Stores the model Profiles value used by the Inline selection ai workflow.
 */
const modelProfiles = [
  {
    id: 'profile-local',
    name: 'Local Model',
    model_service_address: 'http://localhost:8001',
    model_name: 'local-model',
    request_mode: 'chat',
    context_limit: 32768,
    api_key: null,
    temperature_defaults: { drafting: 0.8, editing: 0.45, analysis: 0.2 },
    structured_output_reliability: 'medium',
    long_form_suitability: 'good',
    capability_notes: [],
    compatibility_status: 'passed',
    created_at: '2026-05-17T00:00:00Z',
    updated_at: '2026-05-17T00:00:00Z',
    last_tested_at: '2026-05-17T00:00:00Z',
  },
];

/**
 * Renders or coordinates selection Rewrite Response for the Inline selection ai UI flow.
 */
function selectionRewriteResponse() {
  return {
    parsed_response: {
      workflow: 'rewrite',
      status: 'success',
      user_visible_text: 'I slowed the bell action so the beat lands with more weight.',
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
      explanation: 'I slowed the bell action so the beat lands with more weight.',
      rangeStart: 9,
      rangeEnd: 22,
      originalText: 'rang quickly.',
      replacementText: 'tolled once, slowly',
      hunks: [],
    },
  };
}

/**
 * Covers the behavior where the app sends selected unsaved editor text to the selection rewrite workflow.
 */
it('sends selected unsaved editor text to the selection rewrite workflow', async () => {
  const onRunSelectionEdit = vi.fn().mockResolvedValue(selectionRewriteResponse());

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Selection AI Project', path: '/tmp/project' }}
      workspace={workspace}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="The bell rang quickly, then stopped."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onRunSelectionEdit={onRunSelectionEdit}
    />,
  );

  const editor = screen.getByLabelText('Manuscript editor');
  const selectableEditor = editor as unknown as {
    setSelectionRange: (start: number, end: number) => void;
  };
  selectableEditor.setSelectionRange(9, 21);
  fireEvent.select(editor);
  fireEvent.click(screen.getByRole('button', { name: 'Rewrite' }));

  await waitFor(() => expect(onRunSelectionEdit).toHaveBeenCalledTimes(1));
  expect(onRunSelectionEdit).toHaveBeenCalledWith(
    expect.objectContaining({
      workflow: 'rewrite',
      selection: {
        start: 9,
        end: 21,
        text: 'rang quickly',
      },
      loadedDocument: expect.objectContaining({
        content: 'The bell rang quickly, then stopped.',
      }),
    }),
  );
});

/**
 * Covers the behavior where the app opens the Assistant and shows a Rewrite task while selected text is processing.
 */
it('opens the Assistant and shows a Rewrite task while selected text is processing', async () => {
  let resolveSelectionEdit: (value: unknown) => void = () => {};
  const onRunSelectionEdit = vi.fn().mockReturnValue(
    new Promise((resolve) => {
      resolveSelectionEdit = resolve;
    }),
  );

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Selection AI Project', path: '/tmp/project' }}
      workspace={workspace}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="The bell rang quickly, then stopped."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onRunSelectionEdit={onRunSelectionEdit}
    />,
  );

  const editor = screen.getByLabelText('Manuscript editor');
  const selectableEditor = editor as unknown as {
    setSelectionRange: (start: number, end: number) => void;
  };
  selectableEditor.setSelectionRange(9, 21);
  fireEvent.select(editor);
  fireEvent.click(screen.getByRole('button', { name: 'Rewrite' }));

  await waitFor(() => expect(onRunSelectionEdit).toHaveBeenCalledTimes(1));
  const rightPanel = container.querySelector('.assistant-chat-panel') as HTMLElement;
  expect(rightPanel).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Open Assistant' })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  const status = within(rightPanel).getByRole('status');
  expect(status).toHaveTextContent('Rewrite selected text');
  expect(status).toHaveTextContent('Pass 1 · running');

  await act(async () => {
    resolveSelectionEdit(selectionRewriteResponse());
  });
  expect(
    await within(rightPanel).findByText(
      'I slowed the bell action so the beat lands with more weight.',
    ),
  ).toBeInTheDocument();
  expect(within(rightPanel).getByText('Changes ready')).toBeInTheDocument();
  expect(within(rightPanel).getByRole('button', { name: 'Review changes' })).toBeInTheDocument();
});

/**
 * Covers the behavior where the app keeps selected text attached to assistant Ask mode without filling the composer.
 */
it('keeps selected text attached to assistant Ask mode without filling the composer', async () => {
  const onAskAssistant = vi.fn().mockResolvedValue({
    assistant_message: {
      id: 'assistant_chapter-1_selection',
      role: 'assistant',
      text: 'The selected phrasing makes the bell feel urgent.',
      created_at: '2026-05-17T00:00:00Z',
    },
    prepared_request: { context_candidates: [] },
  });

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Selection AI Project', path: '/tmp/project' }}
      workspace={workspace}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="The bell rang quickly, then stopped."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      activeDocumentTabId="chapter-1"
      openDocumentTabs={[
        {
          id: 'chapter-1',
          kind: 'manuscript',
          storyId: 'story-main',
          documentId: 'chapter-1',
          title: 'Chapter 1',
          content: 'The bell rang quickly, then stopped.',
          generation: 3,
        },
      ]}
      onAskAssistant={onAskAssistant}
    />,
  );

  const editor = screen.getByLabelText('Manuscript editor');
  const selectableEditor = editor as unknown as {
    setSelectionRange: (start: number, end: number) => void;
  };
  selectableEditor.setSelectionRange(9, 21);
  fireEvent.select(editor);
  fireEvent.click(screen.getByRole('button', { name: 'Ask' }));

  expect(screen.getByText('Ask mode enabled')).toBeInTheDocument();
  expect(screen.queryByRole('toolbar', { name: 'Selected text AI actions' })).toBeNull();
  expect(onAskAssistant).not.toHaveBeenCalled();

  const rightPanel = container.querySelector('.assistant-chat-panel') as HTMLElement;
  const composer = within(rightPanel).getByLabelText('Ask assistant');
  expect(composer).toHaveValue('');
  await waitFor(() => expect(composer).toHaveFocus());

  fireEvent.change(composer, {
    target: { value: 'What should I know about this?' },
  });
  fireEvent.click(within(rightPanel).getByRole('button', { name: 'Ask' }));

  await waitFor(() => expect(onAskAssistant).toHaveBeenCalledTimes(1));
  const assistantInput = onAskAssistant.mock.calls[0][0];
  // Keep the passage separate so the question cannot silently widen the approved excerpt.
  expect(assistantInput.question).toBe('What should I know about this?');
  expect(assistantInput.selectionAttachment).toMatchObject({
    start: 9,
    end: 21,
    text: 'rang quickly',
    scope: 'selection',
    generation: 3,
  });
  expect(assistantInput.conversationTurns).toEqual([]);
  expect(screen.getByText('What should I know about this?')).toBeInTheDocument();
  expect(screen.queryByText(/Answer about this selected passage/)).not.toBeInTheDocument();
  expect(screen.queryByText('Ask mode enabled')).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Exit Ask mode' })).not.toBeInTheDocument();
  expect(
    await screen.findByText('The selected phrasing makes the bell feel urgent.'),
  ).toBeInTheDocument();
});
