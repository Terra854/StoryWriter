/**
 * Covers the Project search workflow at the React integration layer. These tests document the
 * expected user flow and component collaboration.
 */
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { StoryWriterWorkspace } from '../../src/app/StoryWriterUI';
import { searchProject } from '../../src/features/search/project-search.api';
import { renderApp } from './renderApp';

vi.mock('../../src/shared/components/ManuscriptEditor', () => ({
  ManuscriptEditor: ({
    value,
    onChange,
    ariaLabel,
  }: {
    value: string;
    onChange: (value: string) => void;
    ariaLabel: string;
  }) => (
    <textarea
      aria-label={ariaLabel}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ),
}));

vi.mock('../../src/features/search/project-search.api', () => ({
  emptyProjectSearchFilters: () => ({
    contentTypes: [],
    storyIds: [],
    categoryIds: [],
    statuses: [],
  }),
  loadProjectSearchFilters: vi.fn().mockResolvedValue({
    contentTypes: [
      { id: 'manuscript', label: 'Manuscripts', count: 1 },
      { id: 'world_entry', label: 'World entries', count: 1 },
    ],
    stories: [{ id: 'story-main', label: 'Test Story', count: 1 }],
    categories: [{ id: 'cat_character', label: 'Character', count: 1 }],
    statuses: [{ id: 'draft', label: 'Draft', count: 2 }],
  }),
  searchProject: vi.fn().mockResolvedValue({
    query: 'Yuzuki',
    resultCount: 1,
    results: [
      {
        id: 'world-entry:entry_yuzuki:0',
        targetType: 'world_entry',
        targetId: 'world-entry:entry_yuzuki',
        storyId: null,
        documentId: null,
        entryId: 'entry_yuzuki',
        categoryId: 'cat_character',
        status: 'draft',
        title: 'Yuzuki Akiyama',
        sourceLabel: 'Character',
        snippet: 'Yuzuki Akiyama dances under moonlit glass.',
        line: 1,
        matchStart: 0,
        matchEnd: 6,
        openTargetId: 'world-entry:entry_yuzuki',
        isOpenEditorVersion: false,
        score: 125,
      },
    ],
    filters: {
      contentTypes: [],
      storyIds: [],
      categoryIds: [],
      statuses: [],
    },
  }),
}));

/**
 * Stores the workspace value used by the Project search workflow.
 */
const workspace = {
  project_id: 'project-1',
  project_name: 'Search Project',
  root_path: '/tmp/search-project',
  active_story_id: 'story-main',
  active_document_id: 'chapter-1',
  stories: [
    {
      id: 'story-main',
      project_id: 'project-1',
      name: 'Test Story',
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
      id: 'entry_yuzuki',
      project_id: 'project-1',
      category_id: 'cat_character',
      name: 'Yuzuki Akiyama',
      aliases: [],
      status: 'draft',
      summary: 'Dancer.',
      notes_path: 'world/entries/entry_yuzuki.md',
      pinned: false,
    },
  ],
};

/**
 * Covers the behavior where the app searches from the real project search activity and opens a result.
 */
it('searches from the real project search activity and opens a result', async () => {
  const onOpenWorldEntryDocument = vi.fn();
  renderApp(
    <StoryWriterWorkspace
      project={{ id: 'project-1', name: 'Search Project', path: '/tmp/search-project' }}
      workspace={workspace}
      activeDocument={{
        story_id: 'story-main',
        document_id: 'chapter-1',
        title: 'Chapter 1',
        content: 'Unsaved Yuzuki note',
        word_count: 4,
        scene_count: 0,
        last_saved_at: null,
      }}
      documentContent="Unsaved Yuzuki note"
      onOpenWorldEntryDocument={onOpenWorldEntryDocument}
    />,
  );

  fireEvent.click(screen.getByRole('button', { name: 'Search' }));
  fireEvent.change(screen.getByRole('textbox', { name: 'Search project' }), {
    target: { value: 'Yuzuki' },
  });

  await waitFor(() => {
    expect(searchProject).toHaveBeenCalledWith(
      '/tmp/search-project',
      expect.objectContaining({
        loadedDocuments: expect.arrayContaining([
          expect.objectContaining({ content: 'Unsaved Yuzuki note' }),
        ]),
      }),
    );
  });

  fireEvent.click((await screen.findByText('Yuzuki Akiyama')).closest('button')!);
  expect(onOpenWorldEntryDocument).toHaveBeenCalledWith('entry_yuzuki');
});
