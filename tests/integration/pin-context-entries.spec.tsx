/**
 * Covers the Pin context entries workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { PinContextEntriesView } from '../../src/features/context/pin-context-entries';
import type { PinContextCandidate } from '../../src/features/context/pin-context-entries.types';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Pin context entries workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Pinned Project',
  root_path: '/tmp/pinned-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  active_tab_id: null,
  open_tabs: [],
  tabs_initialized: false,
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Pinned Project',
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
      word_count: 42,
      scene_count: 1,
      created_at: '',
      updated_at: '',
      last_saved_at: null,
    },
  ],
  world_categories: [
    {
      id: 'cat_character',
      project_id: 'project-1',
      name: 'Character',
      plural_name: 'Characters',
      icon_key: 'user',
      accent_color: '#d8a76f',
      display_order: 1,
      default_open: true,
    },
  ],
  world_entries: [
    {
      id: 'entry_lyra',
      project_id: 'project-1',
      category_id: 'cat_character',
      name: 'Lyra',
      aliases: [],
      status: 'draft',
      summary: 'Bell listener.',
      notes_path: 'world/entries/entry_lyra.md',
      pinned: true,
    },
    {
      id: 'entry_vex',
      project_id: 'project-1',
      category_id: 'cat_character',
      name: 'Vex',
      aliases: [],
      status: 'draft',
      summary: 'A relevant automatic candidate.',
      notes_path: 'world/entries/entry_vex.md',
      pinned: false,
    },
  ],
};

/**
 * Covers the behavior where the app shows pinned entries in the workspace context panel as guaranteed candidates.
 */
it('shows pinned entries in the workspace context panel as guaranteed candidates', () => {
  const onSetContextEntryPin = vi.fn().mockResolvedValue(null);

  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Pinned Project', path: '/tmp/pinned-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: 'Lyra met Vex.',
        word_count: 42,
        scene_count: 1,
        last_saved_at: null,
      }}
      documentTitle="Chapter 1"
      documentContent="Lyra met Vex."
      onSetContextEntryPin={onSetContextEntryPin}
    />,
  );

  const contextPanel = screen.getByRole('complementary', { name: 'Context panel' });
  expect(within(contextPanel).getByText('AI Context Packet')).toBeInTheDocument();
  expect(within(contextPanel).getAllByText('Lyra')).not.toHaveLength(0);
  expect(within(contextPanel).getByText('pinned · guaranteed')).toBeInTheDocument();

  fireEvent.click(within(contextPanel).getByRole('button', { name: 'Unpin context' }));
  expect(onSetContextEntryPin).toHaveBeenCalledWith('entry_lyra', false);
});

/**
 * Covers the behavior where the app previews a context packet with pinned and automatic candidates.
 */
it('previews a context packet with pinned and automatic candidates', () => {
  const automatic: PinContextCandidate[] = [
    {
      item_type: 'world_entry',
      id: 'entry_vex',
      title: 'Vex',
      content: 'A relevant automatic candidate.',
      reason: 'Mentioned in active manuscript',
      priority: 10,
      source: 'automatic',
      inclusion: 'selected',
    },
  ];

  renderApp(
    <PinContextEntriesView entries={workspace.world_entries} automaticCandidates={automatic} />,
  );

  expect(screen.getByText('Lyra')).toBeInTheDocument();
  expect(screen.getByText('Vex')).toBeInTheDocument();
  expect(screen.getByText('Automatically selected')).toBeInTheDocument();
});
