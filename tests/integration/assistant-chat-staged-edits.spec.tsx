/**
 * Covers the Assistant chat staged edits workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

vi.mock('../../src/shared/components/ManuscriptEditor', () => ({
  ManuscriptEditor: ({
    value,
    onChange,
    ariaLabel,
    className,
  }: {
    value: string;
    onChange: (value: string) => void;
    ariaLabel: string;
    className?: string;
  }) => (
    <textarea
      aria-label={ariaLabel}
      className={className}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ),
}));

/**
 * Stores the workspace value used by the Assistant chat staged edits workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Assistant Edit Project',
  root_path: '/tmp/assistant-edit-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  active_tab_id: null,
  open_tabs: [],
  tabs_initialized: false,
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Assistant Edit Project',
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
 * Stores the model Profiles value used by the Assistant chat staged edits workflow.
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
 * Covers the behavior where the app stages assistant chat edits into the inline review flow.
 */
it('stages assistant chat edits into the inline review flow', async () => {
  const onDocumentChange = vi.fn();
  const onAskAssistant = vi.fn().mockResolvedValue({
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
  });

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{
        id: 'project-1',
        name: 'Assistant Edit Project',
        path: '/tmp/assistant-edit-project',
      }}
      workspace={workspace}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="The bell rang quickly."
      onDocumentChange={onDocumentChange}
      onAskAssistant={onAskAssistant}
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));
  const rightPanel = container.querySelector('.assistant-chat-panel') as HTMLElement;
  fireEvent.change(within(rightPanel).getByLabelText('Ask assistant'), {
    target: { value: 'Rewrite the bell action.' },
  });
  fireEvent.click(within(rightPanel).getByRole('button', { name: 'Ask' }));

  expect(await screen.findByText('Changes ready')).toBeInTheDocument();
  expect(within(rightPanel).getByRole('button', { name: 'Review changes' })).toBeInTheDocument();
  expect(onDocumentChange).not.toHaveBeenCalled();

  fireEvent.click(await screen.findByRole('button', { name: 'Accept all' }));
  await waitFor(() =>
    expect(onDocumentChange).toHaveBeenCalledWith(
      'The bell tolled once, slowly.',
      expect.objectContaining({
        revisionSource: 'ai_assisted',
        revisionSummary: 'Assistant edit staged',
      }),
    ),
  );
});
