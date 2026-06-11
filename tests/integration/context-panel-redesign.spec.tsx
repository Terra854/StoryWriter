/**
 * Covers the Context panel redesign workflow at the React integration layer. These tests
 * document the expected user flow and component collaboration.
 */
import { fireEvent, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { renderApp } from './renderApp';

/**
 * Stores the workspace value used by the Context panel redesign workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Context Panel Project',
  root_path: '/tmp/context-panel-project',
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
      notes_path: 'world/entries/entry_lyra.md',
      pinned: false,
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
 * Covers the behavior where the app updates the right context panel when switching between manuscript and world entry
 * tabs.
 */
it('updates the right context panel when switching between manuscript and world entry tabs', () => {
  const onReadWorldEntry = vi.fn().mockResolvedValue({
    entry: workspace.world_entries[0],
    notes: 'Lyra profile notes.',
    facts: [],
    workspace,
  });
  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{
        id: 'project-1',
        name: 'Context Panel Project',
        path: '/tmp/context-panel-project',
      }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: 'Lyra leaves the Citadel.',
        word_count: 5,
        scene_count: 1,
        last_saved_at: null,
      }}
      documentTitle="Chapter 1"
      documentContent="Lyra leaves the Citadel."
      activeDocumentTabId="story-main:chapter-1"
      onReadWorldEntry={onReadWorldEntry}
    />,
  );

  const contextPanel = container.querySelector('.derived-context-panel') as HTMLElement;
  expect(within(contextPanel).getByText('Linked Mentions')).toBeInTheDocument();
  expect(within(contextPanel).getAllByText('Lyra').length).toBeGreaterThan(0);
  expect(within(contextPanel).queryByText('Open Work')).not.toBeInTheDocument();

  fireEvent.click(within(contextPanel).getByRole('button', { name: /first mention near 0/ }));
  expect(onReadWorldEntry).toHaveBeenCalledWith('entry_lyra');
});
