/**
 * Tests Project search behavior for the search feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app project search frontend behavior for Project Search.
 */
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';

import { ProjectSearchPanel } from './project-search';
import { loadProjectSearchFilters, searchProject, cancelProjectSearch } from './project-search.api';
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
  cancelProjectSearch: vi.fn(async () => {}),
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

/** A partial scan cannot look like no matches, and paging must keep exact source owners. */
it('presents all occurrence pages, scan gaps and source-qualified jumps', async () => {
  const anchor = {
    source: {
      project_id: 'p',
      kind: 'manuscript' as const,
      story_id: 'story-b',
      document_id: 'chapter-1',
    },
    version: 'v',
    field: 'body',
    start: 9,
    end: 13,
    quote: 'Nara',
    before: '🌊 Élan. ',
    after: '.',
    title: 'Opening',
    story_name: 'Second',
  };
  const onOpenCitation = vi.fn();
  vi.mocked(searchProject).mockImplementation(async () => ({
    query: 'Nara',
    filters: { contentTypes: [], categoryIds: [], storyIds: [], statuses: [] },
    resultCount: 1,
    results: [{ ...searchResult, anchor, reason: 'Matched alias' }],
    page: 1,
    total: 40,
    coverage: { searched: 4, failed: ['Unreadable note'] },
  }));
  render(
    <ProjectSearchPanel
      projectPath="/trial"
      loadedDocuments={[]}
      onOpenResult={vi.fn()}
      onOpenCitation={onOpenCitation}
    />,
  );
  fireEvent.change(screen.getByLabelText('Search project'), { target: { value: 'Nara' } });
  expect(await screen.findByText(/Unreadable note/)).toBeInTheDocument();
  expect(screen.getByText(/Matched alias/)).toBeInTheDocument();
  fireEvent.click(screen.getByText('Chapter 1').closest('button')!);
  expect(onOpenCitation).toHaveBeenCalledWith(anchor);
  fireEvent.click(screen.getByRole('button', { name: 'Next page' }));
  await waitFor(() =>
    expect(searchProject).toHaveBeenLastCalledWith('/trial', expect.objectContaining({ page: 2 })),
  );
  fireEvent.click(screen.getByRole('button', { name: 'Refresh search' }));
  await waitFor(() =>
    expect(searchProject).toHaveBeenLastCalledWith('/trial', expect.objectContaining({ page: 1 })),
  );
});

/** A late response must never populate the search surface of another project. */
it('discards a reply if the project changes before matching finishes', async () => {
  let release!: () => void;
  const gate = new Promise<void>((resolve) => {
    release = resolve;
  });
  vi.mocked(searchProject).mockImplementationOnce(async (input) => {
    await gate;
    return {
      query: input,
      filters: { contentTypes: [], categoryIds: [], storyIds: [], statuses: [] },
      resultCount: 1,
      results: [searchResult],
    };
  });
  const { rerender } = render(
    <ProjectSearchPanel projectPath="/old" loadedDocuments={[]} onOpenResult={vi.fn()} />,
  );
  fireEvent.change(screen.getByLabelText('Search project'), { target: { value: 'private' } });
  await waitFor(() => expect(searchProject).toHaveBeenLastCalledWith('/old', expect.anything()));
  const token = vi.mocked(searchProject).mock.calls.slice(-1)[0][1].requestId;
  expect(token).toBeTruthy();
  rerender(<ProjectSearchPanel projectPath="/new" loadedDocuments={[]} onOpenResult={vi.fn()} />);
  await act(async () => {
    expect(cancelProjectSearch).toHaveBeenCalledWith(token);
    release();
    await gate;
  });
  expect(screen.getByLabelText('Search project')).toHaveValue('');
  expect(screen.queryByText('Chapter 1')).not.toBeInTheDocument();
});

/** Unavailable weights must leave an explicit path back to the same literal query. */
it('requires explicit meaning search, drops old hits and recovers without changing the query', async () => {
  render(
    <ProjectSearchPanel projectPath="/tmp/project" loadedDocuments={[]} onOpenResult={vi.fn()} />,
  );
  fireEvent.change(screen.getByLabelText('Search project'), { target: { value: 'glass bridge' } });
  await screen.findByText('Chapter 1');
  expect(searchProject).toHaveBeenLastCalledWith(
    '/tmp/project',
    expect.objectContaining({ semantic: false }),
  );
  vi.mocked(searchProject).mockRejectedValueOnce(new Error('Local model unavailable'));
  fireEvent.click(screen.getByRole('button', { name: 'Similar meaning' }));
  expect(screen.queryByText('Chapter 1')).toBeNull();
  await screen.findByText(/Local model unavailable/i);
  expect(searchProject).toHaveBeenLastCalledWith(
    '/tmp/project',
    expect.objectContaining({ semantic: true, page: 1 }),
  );
  fireEvent.click(screen.getByRole('button', { name: 'Exact wording' }));
  await screen.findByText('Chapter 1');
  expect(searchProject).toHaveBeenLastCalledWith(
    '/tmp/project',
    expect.objectContaining({ semantic: false, query: 'glass bridge' }),
  );
});

/** Identical snippets still need a way to identify which original occurrence will open. */
it('distinguishes the second occurrence and marks its actual context', async () => {
  const anchor = {
    source: {
      project_id: 'p',
      kind: 'manuscript' as const,
      story_id: 'second',
      document_id: 'chapter',
    },
    version: 'v',
    field: 'body',
    start: 12,
    end: 16,
    quote: 'Nara',
    before: 'Nara called ',
    after: '.',
    title: 'Opening',
    story_name: 'Second',
  };
  vi.mocked(searchProject).mockResolvedValueOnce({
    query: 'Nara',
    filters: { contentTypes: [], categoryIds: [], storyIds: [], statuses: [] },
    resultCount: 1,
    results: [{ ...searchResult, anchor, snippet: 'Nara called Nara.' }],
  });
  render(
    <ProjectSearchPanel
      projectPath="/new"
      loadedDocuments={[]}
      onOpenResult={vi.fn()}
      onOpenCitation={vi.fn()}
    />,
  );
  fireEvent.change(screen.getByLabelText('Search project'), { target: { value: 'Nara' } });
  expect(await screen.findByText('12–16')).toBeInTheDocument();
  expect(screen.getByText('Nara', { selector: 'mark' }).previousSibling?.textContent).toEqual(
    'Nara called ',
  );
});

/** A stopped inventory cannot publish partial results or lose the selected query. */
it('allows an in-flight search to be stopped and restarted', async () => {
  vi.clearAllMocks();
  vi.mocked(searchProject).mockImplementationOnce(() => new Promise(() => {}));
  render(
    <ProjectSearchPanel projectPath="/tmp/project" loadedDocuments={[]} onOpenResult={vi.fn()} />,
  );
  fireEvent.change(screen.getByLabelText('Search project'), { target: { value: 'glass bridge' } });
  await waitFor(() => expect(searchProject).toHaveBeenCalledOnce());
  fireEvent.click(screen.getByRole('button', { name: 'Stop search' }));
  expect(cancelProjectSearch).toHaveBeenCalledOnce();
  expect(screen.getByText('Search stopped.')).toBeVisible();
  fireEvent.click(screen.getByRole('button', { name: 'Resume search' }));
  await screen.findByText('Chapter 1');
  expect(searchProject).toHaveBeenCalledTimes(2);
  expect(screen.getByLabelText('Search project')).toHaveValue('glass bridge');
});
