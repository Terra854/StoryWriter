/**
 * Covers the Entity peek cards workflow at the React integration layer. These tests document
 * the expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import type { EntityPeekCardResult } from '../../src/features/context/entity-peek-cards.types';
import { renderApp } from './renderApp';

vi.mock('../../src/features/search/project-search.api', () => ({
  emptyProjectSearchFilters: () => ({
    contentTypes: [],
    storyIds: [],
    categoryIds: [],
    statuses: [],
  }),
  loadProjectSearchFilters: vi.fn().mockResolvedValue({
    contentTypes: [],
    stories: [],
    categories: [],
    statuses: [],
  }),
  searchProject: vi.fn().mockResolvedValue({
    query: '',
    resultCount: 0,
    results: [],
    filters: {
      contentTypes: [],
      storyIds: [],
      categoryIds: [],
      statuses: [],
    },
  }),
}));

/**
 * Stores the workspace value used by the Entity peek cards workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Peek Project',
  root_path: '/tmp/peek-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Peek Project',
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
      status: 'canon',
      summary: 'Bell listener.',
      notes_path: 'world/entries/entry_lyra.md',
      pinned: false,
    },
  ],
};

/**
 * Stores the peek Result value used by the Entity peek cards workflow.
 */
const peekResult: EntityPeekCardResult = {
  card: {
    entry_id: 'entry_lyra',
    name: 'Lyra',
    category_id: 'cat_character',
    category_name: 'Character',
    category_icon: 'user',
    category_accent: '#d8a76f',
    status: 'canon',
    summary: 'Bell listener.',
    pinned: false,
    current_state: '1 active fact for year 0',
    facts: [
      {
        id: 'fact_role',
        predicate: 'role',
        value: 'listener',
        source: 'manual',
        status: 'accepted',
        active: true,
        valid_from: null,
        valid_to: null,
      },
    ],
    notes_excerpt: 'Keeps watch at the inner gate.',
  },
  workspace,
};

/**
 * Covers the behavior where the app shows an entity peek card for linked manuscript references before opening the
 * entry.
 */
it('shows an entity peek card for linked manuscript references before opening the entry', async () => {
  const onReadEntityPeekCard = vi.fn().mockResolvedValue(peekResult);
  const onOpenWorldEntryDocument = vi.fn();
  const { container } = renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Peek Project', path: '/tmp/peek-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: 'Lyra hears the bell.',
        word_count: 4,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentTitle="Chapter 1"
      documentContent="Lyra hears the bell."
      onReadEntityPeekCard={onReadEntityPeekCard}
      onOpenWorldEntryDocument={onOpenWorldEntryDocument}
    />,
  );

  await waitFor(() => {
    expect(container.querySelector('.cm-entity-link')).toBeInstanceOf(HTMLElement);
  });

  fireEvent.click(container.querySelector('.cm-entity-link') as HTMLElement);

  expect(onReadEntityPeekCard).toHaveBeenCalledWith('entry_lyra', 0);
  expect(onOpenWorldEntryDocument).not.toHaveBeenCalled();
  const dialog = await screen.findByRole('dialog', { name: 'Entity peek: Lyra' });
  expect(dialog).toBeInTheDocument();
  expect(within(dialog).getAllByText('Bell listener.')).not.toHaveLength(0);
  expect(within(dialog).getByText('listener')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Open entry' }));
  expect(onOpenWorldEntryDocument).toHaveBeenCalledWith('entry_lyra');
});
