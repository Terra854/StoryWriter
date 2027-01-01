/**
 * Tests Context panel redesign behavior for the context feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app context assembly frontend behavior for Context Panel Redesign.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { DerivedContextPanelView } from './context-panel-redesign';
import { buildDerivedContextPanelModel } from './context-panel-redesign.store';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';

/**
 * Stores the workspace value used by the Context panel redesign workflow.
 */
const workspace: ProjectWorkspace = {
  project_id: 'project-1',
  project_name: 'Context Project',
  root_path: '/tmp/context-project',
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
      word_count: 8,
      scene_count: 1,
      entity_links: [],
      pinned: false,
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
      notes_path: 'world/entry_lyra.md',
      pinned: true,
    },
  ],
  timeline_events: [
    {
      id: 'event-1',
      project_id: 'project-1',
      title: 'Citadel vow',
      description: 'Lyra swears not to leave.',
      date_mode: 'exact',
      year: 100,
      tags: [],
      created_at: '',
      updated_at: '',
    },
  ],
};

/**
 * Covers the behavior where the app builds a manuscript context panel from live content, findings, and AI context
 * candidates.
 */
it('builds a manuscript context panel from live content, findings, and AI context candidates', () => {
  const model = buildDerivedContextPanelModel({
    workspace,
    activeDocument: {
      story_id: 'story-main',
      document_id: 'chapter-1',
      title: 'Chapter 1',
      content: '',
      word_count: 8,
      scene_count: 1,
    },
    activeDocumentTitle: 'Chapter 1',
    activeDocumentContent: 'Lyra leaves the Citadel.',
    continuityIssues: [
      {
        id: 'issue-1',
        document_id: 'chapter-1',
        range: { start: 0, end: 4 },
        severity: 'High',
        message: 'Lyra leaves despite canon context.',
        related_entry_ids: ['entry_lyra'],
        related_fact_ids: [],
        suggested_action: 'Keep Lyra inside or explain the exception.',
        status: 'open',
      },
      {
        id: 'issue-resolved',
        document_id: 'chapter-1',
        range: { start: 6, end: 12 },
        severity: 'Warning',
        message: 'Resolved continuity finding should stay hidden.',
        related_entry_ids: ['entry_lyra'],
        related_fact_ids: [],
        suggested_action: 'Already handled.',
        status: 'resolved',
      },
    ],
    selectedContinuityIssueId: 'issue-1',
    automaticContextCandidates: [
      {
        item_type: 'world_entry',
        id: 'entry_lyra',
        title: 'Lyra',
        content: 'Lyra never leaves.',
        reason: 'Mentioned in the active manuscript.',
        priority: 0,
        source: 'automatic',
        inclusion: 'selected',
      },
    ],
    viewYear: 101,
  });

  expect(model.mode).toBe('manuscript');
  expect(model.sections.find((section) => section.id === 'linked-mentions')?.items[0].title).toBe(
    'Lyra',
  );
  expect(
    model.sections.find((section) => section.id === 'continuity-findings')?.items[0],
  ).toMatchObject({
    title: 'Model interpretation for review — Lyra leaves despite canon context.',
    detail: 'Check the passages in Continuity.',
    selected: true,
  });
  expect(
    model.sections.find((section) => section.id === 'continuity-findings')?.items,
  ).toHaveLength(1);

  const onOpenWorldEntry = vi.fn();
  const onSelectContinuityIssue = vi.fn();
  const onIgnoreAutomaticEntry = vi.fn();
  render(
    <DerivedContextPanelView
      model={model}
      actions={{ onOpenWorldEntry, onSelectContinuityIssue, onIgnoreAutomaticEntry }}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: /first mention near 0/ }));
  expect(onOpenWorldEntry).toHaveBeenCalledWith('entry_lyra');
  fireEvent.click(screen.getByRole('button', { name: /Lyra leaves despite canon context/ }));
  expect(onSelectContinuityIssue).toHaveBeenCalledWith('issue-1');
  expect(screen.getByText('Timeline Context')).toBeInTheDocument();
  expect(screen.getByText('AI Context Packet')).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Hide suggestion' }));
  expect(onIgnoreAutomaticEntry).toHaveBeenCalledWith('entry_lyra');
  expect(screen.getByText(/exclude the source/i)).toBeInTheDocument();
});

/**
 * Covers the behavior where the app switches to world-entry context without showing manuscript form controls.
 */
it('switches to world-entry context without showing manuscript form controls', () => {
  const entry = workspace.world_entries![0];
  const model = buildDerivedContextPanelModel({
    workspace,
    entry,
    category: workspace.world_categories![0],
    activeTab: { id: 'world-entry:entry_lyra', kind: 'worldEntry', title: 'Lyra' },
  });

  render(<DerivedContextPanelView model={model} />);

  expect(screen.getByText('Character entry')).toBeInTheDocument();
  expect(screen.getByText('Scene And Story Usage')).toBeInTheDocument();
  expect(screen.queryByText('Save entry')).not.toBeInTheDocument();
  expect(screen.queryByLabelText('Name')).not.toBeInTheDocument();
});

/** The panel, editor and automatic eligibility must share the same explicit override. */
it('uses the saved owner for one occurrence while an empty draft suppresses saved mentions', () => {
  const owner = workspace.world_entries![0];
  const collision = { ...owner, id: 'other', name: 'Ari', aliases: ['Lyra'] };
  const input = {
    workspace: { ...workspace, world_entries: [owner, collision] },
    activeDocument: {
      story_id: 'story-main',
      document_id: 'chapter-1',
      title: 'Chapter',
      content: 'Lyra',
      word_count: 1,
      scene_count: 1,
      last_saved_at: null,
      entity_links: [
        {
          id: 'choice',
          document_id: 'chapter-1',
          entry_id: 'other',
          range_start: 0,
          range_end: 4,
          text: 'Lyra',
          status: 'verified',
        },
      ],
    },
  };
  const mentions = (activeDocumentContent: string) =>
    buildDerivedContextPanelModel({ ...input, activeDocumentContent }).sections.find(
      (section) => section.id === 'linked-mentions',
    )!.items;
  expect(mentions('Lyra')[0].entryId).toBe('other');
  expect(mentions('')).toEqual([]);
});
