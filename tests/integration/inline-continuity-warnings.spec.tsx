/**
 * Covers the Inline continuity warnings workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { verifiedContinuity } from '../fixtures/verified-continuity';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

afterEach(() => vi.restoreAllMocks());

/**
 * Stores the workspace value used by the Inline continuity warnings workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Inline Warning Project',
  root_path: '/tmp/inline-warning-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  active_tab_id: null,
  open_tabs: [],
  tabs_initialized: false,
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Main Story',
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
      word_count: 5,
      scene_count: 1,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
  ],
  world_categories: [
    {
      id: 'cat-character',
      project_id: 'project-1',
      name: 'Character',
      plural_name: 'Characters',
      icon_key: 'user',
      accent_color: '#d8a76f',
      display_order: 0,
      default_open: true,
    },
  ],
  world_entries: [
    {
      id: 'entry_lyra',
      project_id: 'project-1',
      category_id: 'cat-character',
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
 * Stores the active Document value used by the Inline continuity warnings workflow.
 */
const activeDocument = {
  story_id: 'story-main',
  document_id: 'chapter-1',
  title: 'Chapter 1',
  content: 'Lyra leaves the Citadel before dawn.',
  word_count: 6,
  scene_count: 1,
  last_saved_at: null,
};

/**
 * Stores the model Profiles value used by the Inline continuity warnings workflow.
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
 * Covers the behavior where the app selects a continuity finding and shows supporting world context.
 */
it('selects a continuity finding and shows supporting world context', async () => {
  const { finding, manuscript, bridge } = verifiedContinuity(workspace, activeDocument);
  const onOpenEvidenceOwner = vi.fn(async () => true);
  const onRunContinuityAudit = vi.fn().mockResolvedValue({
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
        excerpt: activeDocument.content,
        word_count: 6,
        scene_count: 1,
      },
      worldbuilding_catalog: [],
      context_plan: {
        id: 'context-plan',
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
    retrieval_steps: [],
    coverage: {
      completed: ['manuscript'],
      missing: [],
      evidence: { 'issue-lyra': [{ section_id: 'manuscript', ...finding.range }] },
    },
    issues: [
      {
        id: 'issue-lyra',
        document_id: 'chapter-1',
        ...finding,
        severity: 'Warning',
        message: 'Lyra leaves despite canon context.',
        related_entry_ids: ['entry_lyra'],
        related_fact_ids: [],
        suggested_action: 'Clarify whether this is a deliberate exception.',
        status: 'open',
      },
    ],
    workspace,
  });

  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{
        id: 'project-1',
        name: 'Inline Warning Project',
        path: '/tmp/inline-warning-project',
      }}
      workspace={workspace}
      activeDocument={activeDocument}
      documentTitle="Chapter 1"
      documentContent="Lyra leaves the Citadel before dawn."
      modelProfiles={modelProfiles}
      activeModelProfileId="profile-local"
      onRunContinuityAudit={onRunContinuityAudit}
      onOpenEvidenceOwner={onOpenEvidenceOwner}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Continuity' }));
  const panel = container.querySelector('.continuity-audit-panel') as HTMLElement;
  fireEvent.click(within(panel).getByRole('button', { name: 'Run audit' }));

  await waitFor(() => expect(onRunContinuityAudit).toHaveBeenCalledTimes(1));
  fireEvent.click(
    await within(panel).findByRole('button', { name: /Open source 1 · Main Story · Chapter 1/ }),
  );
  await waitFor(() =>
    expect(onOpenEvidenceOwner).toHaveBeenCalledWith(manuscript, expect.any(Function)),
  );
  expect(bridge).toHaveBeenCalledWith('validate_story_evidence', {
    request: expect.objectContaining({
      project_path: workspace.root_path,
      anchors: [manuscript],
    }),
  });
  await screen.findByRole('region', { name: 'Selected continuity warning' });

  const contextPanel = container.querySelector('.derived-context-panel') as HTMLElement;
  const selected = within(contextPanel).getByRole('region', { name: 'Selected continuity warning' });
  expect(within(selected).getByText('Continuity check')).toBeInTheDocument();
  expect(within(selected).getByText('Model interpretation')).toBeInTheDocument();
  expect(
    within(contextPanel).getAllByText('Lyra leaves despite canon context.').length,
  ).toBeGreaterThan(0);
  expect(
    within(contextPanel).getAllByText('Lyra never leaves the Citadel.').length,
  ).toBeGreaterThan(0);
});
