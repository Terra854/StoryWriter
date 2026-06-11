/**
 * Tests Project search behavior for the search feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app project search frontend behavior for Project Search.
 */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';

import { ProjectSearchPanel } from './project-search';
import { loadProjectSearchFilters, searchProject } from './project-search.api';
import type { ProjectSearchResult } from './project-search.types';

vi.mock('./project-search.api', () => ({
  emptyProjectSearchFilters: () => ({
    contentTypes: [],
    storyIds: [],
    categoryIds: [],
    statuses: [],
  }),
  loadProjectSearchFilters: vi.fn(),
  searchProject: vi.fn(),
}));

/**
 * Stores the search Result value used by the Project search workflow.
 */
const searchResult: ProjectSearchResult = {
  id: 'manuscript:story-main:chapter-1:12',
  targetType: 'manuscript',
  targetId: 'story-main:chapter-1',
  storyId: 'story-main',
  documentId: 'chapter-1',
  entryId: null,
  categoryId: null,
  status: 'draft',
  title: 'Chapter 1',
  sourceLabel: 'Test Story',
  snippet: 'The glass bridge waited below.',
  line: 4,
  matchStart: 12,
  matchEnd: 24,
  openTargetId: 'story-main:chapter-1',
  isOpenEditorVersion: true,
  score: 100,
};

beforeEach(() => {
  vi.mocked(loadProjectSearchFilters).mockResolvedValue({
    contentTypes: [
      { id: 'manuscript', label: 'Manuscripts', count: 1 },
      { id: 'world_entry', label: 'World entries', count: 1 },
    ],
    stories: [{ id: 'story-main', label: 'Test Story', count: 1 }],
    categories: [{ id: 'cat_location', label: 'Location', count: 1 }],
    statuses: [{ id: 'draft', label: 'Draft', count: 1 }],
  });
  vi.mocked(searchProject).mockResolvedValue({
    query: 'glass bridge',
    resultCount: 1,
    results: [searchResult],
    filters: {
      contentTypes: [],
      storyIds: [],
      categoryIds: [],
      statuses: [],
    },
  });
});

/**
 * Covers the behavior where the app searches project content and opens a selected result.
 */
it('searches project content and opens a selected result', async () => {
  const onOpenResult = vi.fn();
  render(
    <ProjectSearchPanel
      projectPath="/tmp/project"
      loadedDocuments={[
        {
          storyId: 'story-main',
          documentId: 'chapter-1',
          title: 'Chapter 1',
          content: 'The glass bridge waited below.',
          targetType: 'manuscript',
        },
      ]}
      onOpenResult={onOpenResult}
    />,
  );

  fireEvent.change(screen.getByLabelText('Search project'), {
    target: { value: 'glass bridge' },
  });

  await waitFor(() => {
    expect(searchProject).toHaveBeenCalledWith(
      '/tmp/project',
      expect.objectContaining({
        query: 'glass bridge',
        loadedDocuments: expect.arrayContaining([
          expect.objectContaining({ content: 'The glass bridge waited below.' }),
        ]),
      }),
    );
  });

  fireEvent.click((await screen.findByText('Chapter 1')).closest('button')!);
  expect(onOpenResult).toHaveBeenCalledWith(searchResult);
});

/**
 * Covers the behavior where the app applies search filters to the request.
 */
it('applies search filters to the request', async () => {
  render(
    <ProjectSearchPanel projectPath="/tmp/project" loadedDocuments={[]} onOpenResult={vi.fn()} />,
  );

  fireEvent.click(await screen.findByRole('button', { name: /World entries/i }));
  fireEvent.click(await screen.findByRole('button', { name: /Location/i }));
  fireEvent.change(screen.getByLabelText('Search project'), {
    target: { value: 'bridge' },
  });

  await waitFor(() => {
    expect(searchProject).toHaveBeenLastCalledWith(
      '/tmp/project',
      expect.objectContaining({
        filters: expect.objectContaining({
          contentTypes: ['world_entry'],
          categoryIds: ['cat_location'],
        }),
      }),
    );
  });
});

/**
 * Covers the behavior where the app keeps story and category filters tied to compatible result types.
 */
it('keeps story and category filters tied to compatible result types', async () => {
  render(
    <ProjectSearchPanel projectPath="/tmp/project" loadedDocuments={[]} onOpenResult={vi.fn()} />,
  );

  fireEvent.click(await screen.findByRole('button', { name: /World entries/i }));
  fireEvent.click(await screen.findByRole('button', { name: /Test Story/i }));
  fireEvent.change(screen.getByLabelText('Search project'), {
    target: { value: 'bridge' },
  });

  await waitFor(() => {
    expect(searchProject).toHaveBeenLastCalledWith(
      '/tmp/project',
      expect.objectContaining({
        filters: expect.objectContaining({
          contentTypes: ['manuscript'],
          storyIds: ['story-main'],
          categoryIds: [],
        }),
      }),
    );
  });
});

/**
 * Covers the behavior where the app clears active filters without losing the current query.
 */
it('clears active filters without losing the current query', async () => {
  render(
    <ProjectSearchPanel projectPath="/tmp/project" loadedDocuments={[]} onOpenResult={vi.fn()} />,
  );

  fireEvent.click(await screen.findByRole('button', { name: /World entries/i }));
  fireEvent.change(screen.getByLabelText('Search project'), {
    target: { value: 'bridge' },
  });

  await waitFor(() => {
    expect(searchProject).toHaveBeenLastCalledWith(
      '/tmp/project',
      expect.objectContaining({
        filters: expect.objectContaining({ contentTypes: ['world_entry'] }),
      }),
    );
  });

  fireEvent.click(screen.getByRole('button', { name: 'Clear' }));

  await waitFor(() => {
    expect(searchProject).toHaveBeenLastCalledWith(
      '/tmp/project',
      expect.objectContaining({
        query: 'bridge',
        filters: expect.objectContaining({ contentTypes: [] }),
      }),
    );
  });
});
