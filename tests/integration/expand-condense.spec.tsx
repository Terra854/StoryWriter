/**
 * Covers the Expand condense workflow at the React integration layer. These tests document the
 * expected user flow and component collaboration.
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
            right: 180,
            bottom: 140,
            width: 100,
            height: 20,
          },
        });
      }}
    />
  ),
}));

/**
 * Stores the workspace value used by the Expand condense workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Expand Condense Project',
  root_path: '/tmp/expand-condense-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  active_tab_id: null,
  open_tabs: [],
  tabs_initialized: false,
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Expand Condense Project',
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
      word_count: 2,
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
 * Stores the active Document value used by the Expand condense workflow.
 */
const activeDocument = {
  story_id: 'story-main',
  document_id: 'chapter-1',
  title: 'Chapter 1',
  content: 'She waited.',
  word_count: 2,
  scene_count: 0,
  last_saved_at: null,
};

/**
 * Renders or coordinates response For for the Expand condense UI flow.
 */
function responseFor(workflow: 'expand' | 'condense', replacementText: string) {
  const summary =
    workflow === 'expand'
      ? 'I expanded the waiting beat with a concrete location and sensory tension.'
      : 'I condensed the waiting beat back to its core action.';
  return {
    parsed_response: {
      workflow,
      status: 'success',
      user_visible_text: summary,
      proposed_actions: [
        {
          action_type: 'stage_manuscript_text',
          replacement_text: replacementText,
        },
      ],
      metadata: {},
      warnings: [],
      errors: [],
    },
    prepared_request: {
      workflow,
      instruction_template_id: `${workflow}-selection-v1`,
      active_document: {
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        excerpt: 'She waited.',
        word_count: 2,
        scene_count: 0,
      },
      document_catalog: [],
      context_plan: {
        id: `context_plan_chapter-1_${workflow}`,
        workflow,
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
      id: `selection_${workflow}`,
      workflow,
      title: `${workflow} staged`,
      explanation: summary,
      rangeStart: 0,
      rangeEnd: 11,
      originalText: 'She waited.',
      replacementText,
      hunks: [],
    },
  };
}

/**
 * Covers the behavior where the app runs expand and condense from the inline selection toolbar with loaded editor
 * content.
 */
it('runs expand and condense from the inline selection toolbar with loaded editor content', async () => {
  let resolveExpand: (value: unknown) => void = () => {};
  const onRunSelectionEdit = vi
    .fn()
    .mockReturnValueOnce(
      new Promise((resolve) => {
        resolveExpand = resolve;
      }),
    )
    .mockResolvedValueOnce(responseFor('condense', 'She waited.'));

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Expand Condense Project', path: '/tmp/project' }}
      workspace={workspace}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="She waited."
      modelProfiles={[{
        id: 'local', name: 'Local draft', model_name: 'synthetic', compatibility_status: 'passed',
        model_service_address: 'http://offline.test/v1', context_limit: 32768,
      }]}
      activeModelProfileId="local"
      onRunSelectionEdit={onRunSelectionEdit}
    />,
  );

  const editor = screen.getByLabelText('Manuscript editor');
  const selectableEditor = editor as unknown as {
    setSelectionRange: (start: number, end: number) => void;
  };
  selectableEditor.setSelectionRange(0, 11);
  fireEvent.select(editor);
  fireEvent.click(screen.getByRole('button', { name: 'Expand' }));

  await waitFor(() => expect(onRunSelectionEdit).toHaveBeenCalledTimes(1));
  expect(onRunSelectionEdit).toHaveBeenLastCalledWith(
    expect.objectContaining({
      workflow: 'expand',
      selection: { start: 0, end: 11, text: 'She waited.' },
      loadedDocument: expect.objectContaining({ content: 'She waited.' }),
    }),
  );
  const rightPanel = container.querySelector('.assistant-chat-panel') as HTMLElement;
  expect(rightPanel).toBeTruthy();
  expect(within(rightPanel).getByRole('status')).toHaveTextContent('Expand selected text');
  expect(within(rightPanel).queryByText('No messages yet.')).not.toBeInTheDocument();

  await act(async () => {
    resolveExpand(responseFor('expand', 'She waited by the locked gate, listening for footsteps.'));
  });
  expect(await screen.findByText('Changes ready')).toBeInTheDocument();
  expect(
    within(rightPanel).getByText(
      'I expanded the waiting beat with a concrete location and sensory tension.',
    ),
  ).toBeInTheDocument();
  fireEvent.click(await screen.findByRole('button', { name: 'Reject' }));

  selectableEditor.setSelectionRange(0, 11);
  fireEvent.select(editor);
  fireEvent.click(screen.getByRole('button', { name: 'Condense' }));

  await waitFor(() => expect(onRunSelectionEdit).toHaveBeenCalledTimes(2));
  expect(onRunSelectionEdit).toHaveBeenLastCalledWith(
    expect.objectContaining({
      workflow: 'condense',
      selection: { start: 0, end: 11, text: 'She waited.' },
    }),
  );
});
