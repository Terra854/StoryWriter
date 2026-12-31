/**
 * Covers the Continuity audit workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { AiOperationStopped, AiPreviewCancelled } from '../../src/features/ai/ai-operation';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Continuity audit workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Continuity Project',
  root_path: '/tmp/continuity-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  active_tab_id: null,
  open_tabs: [],
  tabs_initialized: false,
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Continuity Project',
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
      scene_count: 1,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
  ],
  world_categories: [],
  world_entries: [
    {
      id: 'entry_lyra',
      project_id: 'project-1',
      category_id: 'cat_character',
      name: 'Lyra',
      aliases: [],
      status: 'canon',
      summary: 'Lyra never leaves the Citadel.',
      notes_path: 'world/entries/entry_lyra.md',
      pinned: true,
    },
  ],
};

/**
 * Stores the active Document value used by the Continuity audit workflow.
 */
const activeDocument = {
  story_id: 'story-main',
  document_id: 'chapter-1',
  title: 'Chapter 1',
  content: 'Saved chapter text.',
  word_count: 3,
  scene_count: 1,
  last_saved_at: null,
};

/**
 * Stores the model Profiles value used by the Continuity audit workflow.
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
 * Renders or coordinates audit Response for the Continuity audit UI flow.
 */
function auditResponse() {
  return {
    parsed_response: {
      workflow: 'continuity_audit',
      status: 'success',
      user_visible_text: 'Found one issue.',
      proposed_actions: [],
      metadata: {},
      warnings: [],
      errors: [],
    },
    prepared_request: {
      workflow: 'continuity_audit',
      instruction_template_id: 'continuity-audit-v1',
      active_document: {
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        excerpt: 'Unsaved current draft text.',
        word_count: 4,
        scene_count: 1,
      },
      worldbuilding_catalog: [],
      context_plan: {
        id: 'context_plan_chapter-1_continuity_audit',
        workflow: 'continuity_audit',
        included: [],
        excluded: [],
        truncated: [],
        estimated_input_tokens: 48,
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
            document_id: 'entry_lyra',
            title: 'Lyra',
            document_type: 'world_entry',
            reason: 'Check Lyra.',
            resolution: 'added',
          },
        ],
        continued: true,
      },
    ],
    issues: [
      {
        id: 'issue-1',
        document_id: 'chapter-1',
        range: null,
        severity: 'Warning' as const,
        message: 'Lyra leaves despite canon context.',
        related_entry_ids: ['entry_lyra'],
        related_fact_ids: [],
        suggested_action: 'Clarify whether this is a deliberate exception.',
        status: 'open',
      },
    ],
    workspace,
  };
}

/**
 * Covers the behavior where the app runs continuity audit from the left activity panel using the current loaded
 * document.
 */
it('runs continuity audit from the left activity panel using the current loaded document', async () => {
  const onRunContinuityAudit = vi.fn().mockResolvedValue(auditResponse());
  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Continuity Project', path: '/tmp/continuity-project' }}
      workspace={workspace}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="Unsaved current draft text."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onRunContinuityAudit={onRunContinuityAudit}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Continuity' }));
  const panel = container.querySelector('.continuity-audit-panel') as HTMLElement;
  expect(within(panel).getByText('No audit has run for this document.')).toBeInTheDocument();

  fireEvent.click(within(panel).getByRole('button', { name: 'Run audit' }));

  await waitFor(() => expect(onRunContinuityAudit).toHaveBeenCalledTimes(1));
  expect(onRunContinuityAudit).toHaveBeenCalledWith(
    expect.objectContaining({
      storyId: 'story-main',
      documentId: 'chapter-1',
      loadedDocument: expect.objectContaining({
        title: 'Chapter 1',
        content: 'Unsaved current draft text.',
      }),
    }),
  );
  expect(await within(panel).findAllByText('Lyra leaves despite canon context.')).toHaveLength(1);
  expect(within(panel).getByText('Requested sources')).toBeInTheDocument();
  expect(within(panel).getByText('Findings')).toBeInTheDocument();
  expect(
    within(panel).getByText('Clarify whether this is a deliberate exception.'),
  ).toBeInTheDocument();

  // An unsuccessful replacement cannot erase a previous review or its inline anchors.
  for (const error of [new AiPreviewCancelled(), new AiOperationStopped(), new Error('Busy')]) {
    onRunContinuityAudit.mockRejectedValueOnce(error);
    fireEvent.click(within(panel).getByRole('button', { name: 'Run audit' }));
    expect(within(panel).getByText(/Showing findings from the previous audit/)).toBeVisible();
    await waitFor(() => expect(within(panel).getByRole('button', { name: 'Run audit' })).toBeEnabled());
    expect(within(panel).getByText('Lyra leaves despite canon context.')).toBeInTheDocument();
  }
  expect(within(panel).getByText(/Busy/)).toBeVisible();
});
